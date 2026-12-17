#!/usr/bin/env python3
"""Métricas de estrutura do código do Eng, com catraca (ADR 0022).

Mede o que a auditoria da 3.0 acompanha — arquivos grandes, funções longas, funções públicas sem
descrição, ciclos entre módulos do núcleo, utilitários repetidos, consultas SQL fora de repositório —
e compara com a base gravada em `tools/metricas-base.json`:

    python3 tools/metricas.py              # mostra as métricas
    python3 tools/metricas.py --conferir   # falha (código 1) se alguma piorou em relação à base
    python3 tools/metricas.py --gravar     # grava a base atual (só quando melhorou de propósito)

Regras fixas, que não dependem da base:
- crates novas da arquitetura 3.0 (`CRATES_LIMPAS`) não podem ter nenhuma violação;
- os utilitários da plataforma (`UNICOS`) não podem ser definidos de novo fora dela;
- todo evento de domínio do núcleo (`impl Evento for X`) precisa estar no registro de reações
  (`crates/core/src/reacoes`).

Conta código de produção: módulos `#[cfg(test)]` e o arquivo de testes de integração ficam de fora.
"""

import json
import os
import re
import sys
from collections import defaultdict

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BASE = os.path.join(RAIZ, "tools", "metricas-base.json")

# Limites da 3.0 (ver ADR 0022).
MAX_LINHAS_ARQUIVO = 800
MAX_LINHAS_FUNCAO = 80

# Crates já no padrão: qualquer violação nelas reprova, mesmo que a base aceite.
CRATES_LIMPAS = [
    # 2.22.0 (etapa 7, parte 3): todos os crates no padrão. Crate novo entra aqui.
    "crates/",
    "apps/",
    # Eng ERP (ADR 0040): o mesmo padrão desde o começo
    "erp/",
]

# Utilitários que só a plataforma define (nome da função → onde mora).
UNICOS = {
    "normalizar": "eng_plataforma::texto",
    "padrao_like": "eng_plataforma::texto",
    "so_digitos": "eng_plataforma::texto",
    "esc": "eng_plataforma::texto::esc_html",
    "esc_br": "eng_plataforma::texto::esc_html_br",
    "esc_html": "eng_plataforma::texto",
    "data_br": "eng_plataforma::tempo",
    "erro_de_disco_cheio": "eng_plataforma::erro",
    "arredondar": "eng_plataforma::dinheiro",
    "moeda": "eng_plataforma::dinheiro::reais",
    "formatar_reais": "eng_plataforma::dinheiro::reais",
    "formatar_milhar": "eng_plataforma::dinheiro::milhar",
}

# Onde a regra dos utilitários únicos vale (Eng Project e Eng BI são programas independentes, sem a
# plataforma: o escape de XML deles fica lá).
ESCOPO_UNICOS = ["crates/core", "crates/servidor", "crates/cli", "crates/shell", "erp/crates"] + [
    f"crates/{c}" for c in ["sistema", "base", "financeiro", "documentos", "projetos", "crm", "contratos",
                            "equipamentos", "campo", "prospeccao", "automacao", "assistente"]
]

PASTAS = ["crates", "apps", "erp"]
IGNORAR = {"target", "gen", "node_modules"}


def arquivos_rs():
    for pasta in PASTAS:
        for raiz, dirs, nomes in os.walk(os.path.join(RAIZ, pasta)):
            dirs[:] = [d for d in dirs if d not in IGNORAR]
            for n in nomes:
                if n.endswith(".rs") and n != "testes_integracao.rs" and n != "build.rs":
                    yield os.path.join(raiz, n)


def sem_testes(texto):
    """Corta o módulo de testes do fim do arquivo (convenção do projeto: `#[cfg(test)]` no fim)."""
    i = texto.find("#[cfg(test)]")
    return texto[:i] if i >= 0 else texto


def funcoes(linhas):
    """Lista (nome, linha inicial, tamanho, pública, documentada) de cada `fn` do arquivo."""
    out = []
    for i, l in enumerate(linhas):
        m = re.match(r"\s*(pub(?:\([a-z]+\))? )?(?:const )?(?:async )?(?:unsafe )?fn (\w+)", l)
        if not m:
            continue
        # tamanho: do `fn` ao fecha-chaves que equilibra (ignora chaves dentro de strings simples)
        prof, comecou, fim = 0, False, i
        for j in range(i, len(linhas)):
            lj = re.sub(r'"(?:\\.|[^"\\])*"', '""', linhas[j])
            lj = re.sub(r"'(?:\\.|[^'\\])'", "''", lj)
            if not comecou and ";" in lj and "{" not in lj:
                break  # declaração sem corpo (trait)
            prof += lj.count("{") - lj.count("}")
            if "{" in lj:
                comecou = True
            if comecou and prof <= 0:
                fim = j
                break
        k = i - 1
        while k >= 0 and linhas[k].strip().startswith("#["):
            k -= 1
        doc = k >= 0 and linhas[k].strip().startswith("///")
        publica = bool(m.group(1)) and m.group(1).startswith("pub ")
        out.append((m.group(2), i + 1, fim - i + 1, publica, doc))
    return out


# Crates de domínio (etapa 5 da ADR 0022) e o núcleo que os junta: os arquivos de topo de cada um
# são os módulos. Pastas dentro de `crates/core/src` (api, comandos, tarefas…) são camadas de cima.
CRATES_DOMINIO = ["sistema", "base", "crm", "prospeccao", "assistente", "core"]


def dependencias_do_nucleo():
    """Quem usa quem entre os módulos (arquivos de topo de `crates/<dominio>/src/*.rs`, pastas de
    módulo `crates/<dominio>/src/<modulo>/mod.rs` e `crates/core/src/*.rs`), pelo caminho
    `crate::modulo` ou `eng_<crate>::modulo`. As pastas `comandos/` ficam de fora: são a camada de
    entrada (nenhum módulo depende delas, então não fecham ciclo), como os comandos do núcleo."""
    onde = {}
    for c in CRATES_DOMINIO:
        pasta = os.path.join(RAIZ, "crates", c, "src")
        if not os.path.isdir(pasta):
            continue
        for n in os.listdir(pasta):
            caminho = os.path.join(pasta, n)
            if n.endswith(".rs") and n not in ("lib.rs", "testes_integracao.rs"):
                onde[n[:-3]] = (c, [caminho])
            elif c != "core" and n != "comandos" and os.path.isfile(os.path.join(caminho, "mod.rs")):
                # módulo em pasta (modelo, repositório, serviço): todos os arquivos dele contam
                onde[n] = (c, sorted(os.path.join(caminho, a) for a in os.listdir(caminho) if a.endswith(".rs")))
    dep = defaultdict(set)
    for m, (c, caminhos) in onde.items():
        s = "\n".join(sem_testes(open(x, encoding="utf-8").read()) for x in caminhos)
        alvos = set(re.findall(r"\b(?:crate|super)::(\w+)", s))
        for grupo in re.findall(r"use (?:crate|eng_\w+)::\{([^;]*)\};", s, re.S):
            alvos |= set(re.findall(r"(?:^|[{,\s])(\w+)", grupo))
        for crate_alvo, mod in re.findall(r"\beng_(\w+)::(\w+)", s):
            if crate_alvo in CRATES_DOMINIO:
                alvos.add(mod)
        dep[m] = {o for o in alvos if o in onde and o != m}
    return list(onde), dep


def ciclos_do_nucleo():
    """Grupos de módulos do núcleo que dependem uns dos outros em círculo, de qualquer tamanho
    (A → B → A, mas também A → B → C → A): os componentes fortemente conexos do grafo (Tarjan).
    Devolve os grupos e o número de ligações."""
    mods, dep = dependencias_do_nucleo()
    indice, baixo, pilha, na_pilha, grupos = {}, {}, [], set(), []
    contador = [0]

    def visitar(v):
        indice[v] = baixo[v] = contador[0]
        contador[0] += 1
        pilha.append(v)
        na_pilha.add(v)
        for w in sorted(dep[v]):
            if w not in indice:
                visitar(w)
                baixo[v] = min(baixo[v], baixo[w])
            elif w in na_pilha:
                baixo[v] = min(baixo[v], indice[w])
        if baixo[v] == indice[v]:
            grupo = []
            while True:
                w = pilha.pop()
                na_pilha.discard(w)
                grupo.append(w)
                if w == v:
                    break
            if len(grupo) > 1:
                grupos.append(tuple(sorted(grupo)))

    sys.setrecursionlimit(10000)
    for m in sorted(mods):
        if m not in indice:
            visitar(m)
    return sorted(grupos), sum(len(v) for v in dep.values())


def comandos_sem_tipo():
    """Comandos ainda no despacho antigo (`"nome" =>` em api.rs), que a etapa 2 transforma em tipos."""
    api = open(os.path.join(RAIZ, "crates", "core", "src", "api.rs"), encoding="utf-8").read()
    nomes = set()
    for linha in api.split("\n"):
        l = linha.lstrip()
        if l.startswith('"') and "=>" in l:
            for n in l.split("=>")[0].split("|"):
                n = n.strip().strip('"')
                if re.fullmatch(r"[a-z0-9_]+", n):
                    nomes.add(n)
    return len(nomes)


def eventos_sem_reacao():
    """Eventos de domínio (`impl Evento for X` em qualquer crate de domínio ou no núcleo) que não
    aparecem no registro de reações (`crates/core/src/reacoes/mod.rs`): um evento avisado sem
    ninguém registrado se perde."""
    registro_txt = os.path.join(RAIZ, "crates", "core", "src", "reacoes", "mod.rs")
    registro = open(registro_txt, encoding="utf-8").read() if os.path.exists(registro_txt) else ""
    pastas = [os.path.join(RAIZ, "crates", c, "src") for c in CRATES_DOMINIO]
    faltando = []
    for caminho in arquivos_rs():
        if not any(caminho.startswith(p) for p in pastas):
            continue
        texto = open(caminho, encoding="utf-8").read()
        for nome in re.findall(r"impl\s+(?:Evento|EventoDeDominio)\s+for\s+(\w+)", texto):
            if f"::{nome}>" not in registro:
                faltando.append(f"{os.path.relpath(caminho, RAIZ)}: {nome}")
    return faltando


def medir_front():
    """Etapa 6: telas por módulo, roteador por tabela e kit de formulários (`app/src`)."""
    src = os.path.join(RAIZ, "app", "src")
    # `erp/` é a árvore das telas do Eng ERP (ADR 0040): outro produto, com o seu App e as suas telas;
    # `complementos/` são as telas dos complementos do ERP, construídas à parte (ADR 0041);
    # `campo/` é o Eng Campo, o aplicativo do celular (fase 8 do acabamento), com o seu App;
    # `obras/` é o Eng Obras, o programa avulso das obras do CNO (17/12), com o seu App
    comuns = ("modulos/", "lib/ui/", "lib/kit/", "lib/prumo/", "erp/", "complementos/", "campo/", "obras/")
    fora, rodapes = [], []
    for raiz, _, arquivos in os.walk(src):
        for n in arquivos:
            if not n.endswith(".svelte"):
                continue
            rel = os.path.relpath(os.path.join(raiz, n), src).replace(os.sep, "/")
            if rel != "App.svelte" and not rel.startswith(comuns):
                fora.append(rel)
            if rel.startswith("modulos/"):
                texto = open(os.path.join(raiz, n), encoding="utf-8").read()
                # rodapé Cancelar/Salvar escrito à mão (o kit tem o FormModal)
                blocos = re.findall(r"\{#snippet rodape\(\)\}(.*?)\{/snippet\}", texto, re.S)
                rodapes += [rel for b in blocos if ">Cancelar</button>" in b]
    app = open(os.path.join(src, "App.svelte"), encoding="utf-8").read()
    return {
        "telas_fora_de_modulo": sorted(fora),
        "rodapes_a_mao": sorted(rodapes),
        "rotas_fora_da_tabela": len(re.findall(r"rota\.partes\[\d\] ===", app)),
    }


def medir():
    m = {
        "arquivos_grandes": [],
        "funcoes_longas": 0,
        "maior_funcao": 0,
        "pub_sem_doc": 0,
        "pub_total": 0,
        "traits": 0,
        "sql_fora_de_repositorio": 0,
        "unicos_repetidos": [],
        "violacoes_crates_limpas": [],
    }
    for caminho in arquivos_rs():
        rel = os.path.relpath(caminho, RAIZ)
        texto = sem_testes(open(caminho, encoding="utf-8").read())
        linhas = texto.split("\n")
        limpa = any(rel.startswith(c) for c in CRATES_LIMPAS)
        if len(linhas) > MAX_LINHAS_ARQUIVO:
            m["arquivos_grandes"].append(rel)
            if limpa:
                m["violacoes_crates_limpas"].append(f"{rel}: {len(linhas)} linhas")
        m["traits"] += len(re.findall(r"^\s*(?:pub )?trait ", texto, re.M))
        # o repositório pode ser um arquivo (`repositorio.rs`) ou uma pasta (`repositorio/`)
        # testes de integração (`tests/`) conferem o banco direto: não são SQL do programa
        if not (rel.endswith("repositorio.rs") or "/repositorio/" in rel or "/tests/" in rel):
            m["sql_fora_de_repositorio"] += texto.count("sqlx::query")
        for nome, ini, tam, publica, doc in funcoes(linhas):
            if tam > MAX_LINHAS_FUNCAO:
                m["funcoes_longas"] += 1
                if limpa:
                    m["violacoes_crates_limpas"].append(f"{rel}:{ini} {nome}: {tam} linhas")
            m["maior_funcao"] = max(m["maior_funcao"], tam)
            if publica:
                m["pub_total"] += 1
                if not doc:
                    m["pub_sem_doc"] += 1
            topo = not linhas[ini - 1].startswith((" ", "\t"))  # função livre, não método
            if nome in UNICOS and topo and any(rel.startswith(e) for e in ESCOPO_UNICOS):
                m["unicos_repetidos"].append(f"{rel}:{ini} {nome} (use {UNICOS[nome]})")
    m["comandos_sem_tipo"] = comandos_sem_tipo()
    m["eventos_sem_reacao"] = eventos_sem_reacao()
    pares, arestas = ciclos_do_nucleo()
    m["ciclos_nucleo"] = len(pares)
    m["ciclos_pares"] = [" → ".join(p) for p in pares]
    m["ligacoes_nucleo"] = arestas
    m["arquivos_grandes"].sort()
    m.update(medir_front())
    return m


# Métricas em que menor é melhor (as listas comparam pelo tamanho).
CATRACA = [
    "comandos_sem_tipo",
    "arquivos_grandes",
    "funcoes_longas",
    "maior_funcao",
    "pub_sem_doc",
    "sql_fora_de_repositorio",
    "ciclos_nucleo",
    "ligacoes_nucleo",
    "telas_fora_de_modulo",
    "rodapes_a_mao",
    "rotas_fora_da_tabela",
]


def valor(m, k):
    v = m[k]
    return len(v) if isinstance(v, list) else v


def main():
    m = medir()
    resumo = {k: valor(m, k) for k in CATRACA + ["pub_total", "traits"]}
    if "--gravar" in sys.argv:
        json.dump({k: m[k] for k in CATRACA}, open(BASE, "w", encoding="utf-8"), ensure_ascii=False, indent=2)
        print("base gravada:", json.dumps(resumo, ensure_ascii=False))
        return 0
    print(json.dumps(resumo, ensure_ascii=False, indent=2))
    if "--conferir" not in sys.argv:
        return 0
    falhas = []
    for v in m["violacoes_crates_limpas"]:
        falhas.append(f"crate no padrão 3.0 com violação: {v}")
    for v in m["unicos_repetidos"]:
        falhas.append(f"utilitário repetido: {v}")
    for v in m["eventos_sem_reacao"]:
        falhas.append(f"evento sem reação registrada em crates/core/src/reacoes: {v}")
    base = json.load(open(BASE, encoding="utf-8"))
    for k in CATRACA:
        if k not in base:
            falhas.append(f"{k} não está na base: grave a base com --gravar")
            continue
        b = len(base[k]) if isinstance(base[k], list) else base[k]
        if valor(m, k) > b:
            extra = ""
            if k == "arquivos_grandes":
                extra = " — novos: " + ", ".join(sorted(set(m[k]) - set(base[k])))
            falhas.append(f"{k} piorou: {b} → {valor(m, k)}{extra}")
    if falhas:
        print("\nREPROVADO (ADR 0022):")
        for f in falhas:
            print("  -", f)
        return 1
    melhorou = [k for k in CATRACA if k in base and valor(m, k) < (len(base[k]) if isinstance(base[k], list) else base[k])]
    if melhorou:
        print("\nmelhorou:", ", ".join(melhorou), "— grave a base nova com --gravar")
    print("\naprovado")
    return 0


if __name__ == "__main__":
    sys.exit(main())

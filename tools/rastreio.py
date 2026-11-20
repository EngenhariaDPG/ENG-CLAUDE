#!/usr/bin/env python3
"""Rastreio das fases do acabamento (docs/acabamento, ADR 0049).

Garante que o trabalho de cada fase segue o que a fase estabeleceu:

* os requisitos (`docs/acabamento/fase-N.md`) seguem as regras de escrita (ASD-STE100 adaptado):
  frases curtas, parágrafos curtos, nenhuma palavra vaga, só os termos do glossário;
* todo teste que cita um requisito (`[F3-R01]`) cita um requisito que existe e foi aceito;
* só uma fase fica "em andamento" de cada vez;
* todo commit da fase em andamento que muda código cita um requisito dela (ou `[fora da fase: motivo]`);
* a fase "feita" tem teste para todos os requisitos aceitos.

Uso:
    python3 tools/rastreio.py              # o relatório: requisitos, situação e os testes de cada um
    python3 tools/rastreio.py --conferir   # recusa (saída 1) o que está fora da regra; senão "aprovado"
    python3 tools/rastreio.py --entrega 3  # antes do instalador: todo requisito aceito da fase 3 tem teste
    python3 tools/rastreio.py --mensagem ARQ  # gancho commit-msg (scripts/hooks): o commit cita o requisito

Só usa a biblioteca padrão do Python.
"""

from __future__ import annotations

import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
PASTA = RAIZ / "docs" / "acabamento"

# --------------------------------------------------------------------------- regras de escrita
# Limites do ASD-STE100 (regras 3, 4 e 5 do LEIA-ME).
MAX_INSTRUCAO = 20  # palavras numa frase de "Como fazer"
MAX_DESCRICAO = 25  # palavras numa frase de descrição
MAX_FRASES = 6  # frases num parágrafo

# Palavras vagas (regra 8): dizem pouco e deixam a decisão para quem lê.
PROIBIDAS = [
    r"talvez", r"deveri(a|am)", r"poderi(a|am)", r"etc\.?", r"e/ou", r"geralmente", r"normalmente",
    r"adequad[oa]s?", r"apropriad[oa]s?", r"se poss[ií]vel", r"quando necess[aá]rio", r"rapidamente",
    r"simplesmente", r"de alguma forma", r"e assim por diante", r"melhorar", r"otimizar",
]

# Onde os testes moram (o código do requisito vai no nome do teste ou num comentário dele).
ONDE_HA_TESTES = [
    ("app/src", "*.test.ts"),
    ("crates", "*.rs"),
    ("erp", "*.rs"),
    ("tools/ponta_a_ponta", "*.py"),
]
# Pastas com código: o commit que muda alguma delas precisa citar o requisito.
PASTAS_DE_CODIGO = ("app/", "crates/", "erp/", "apps/", "tools/ponta_a_ponta/")

CODIGO = re.compile(r"\[(F\d+-R\d+)\]")


@dataclass
class Requisito:
    """Um requisito de uma fase."""

    codigo: str
    titulo: str
    situacao: str = "aceito"


@dataclass
class Fase:
    """Uma fase: a situação, o commit de início e os requisitos."""

    numero: int
    arquivo: Path
    situacao: str
    inicio: str | None
    requisitos: dict[str, Requisito] = field(default_factory=dict)


# --------------------------------------------------------------------------- leitura
def ler_fases() -> list[Fase]:
    """Lê `docs/acabamento/fase-N.md`, na ordem das fases."""
    fases = []
    for arq in sorted(PASTA.glob("fase-*.md"), key=lambda p: int(re.findall(r"\d+", p.stem)[0])):
        texto = arq.read_text(encoding="utf-8")
        numero = int(re.findall(r"\d+", arq.stem)[0])
        sit = re.search(r"\*\*Situação da fase:\*\*\s*(.+)", texto)
        ini = re.search(r"\*\*Início:\*\*\s*([0-9a-f]{7,40})", texto)
        fase = Fase(numero, arq, sit.group(1).strip() if sit else "?", ini.group(1) if ini else None)
        # cada "### F3-R01 — título" seguido do "**Situação:** aceito"
        for m in re.finditer(r"^### (F\d+-R\d+) — (.+?)\n(.*?)(?=^### |\Z)", texto, re.M | re.S):
            s = re.search(r"\*\*Situação:\*\*\s*(\w+)", m.group(3))
            fase.requisitos[m.group(1)] = Requisito(m.group(1), m.group(2).strip(), s.group(1) if s else "?")
        fases.append(fase)
    return fases


def nao_use() -> list[str]:
    """Os termos da coluna "Não use" do glossário que valem sempre (os com parênteses ficam para a revisão)."""
    texto = (PASTA / "LEIA-ME.md").read_text(encoding="utf-8")
    sec = texto.split("## 3. Glossário", 1)[1].split("\n## ", 1)[0]
    termos = []
    for linha in sec.splitlines():
        cols = [c.strip() for c in linha.strip().strip("|").split("|")]
        if len(cols) == 3 and cols[0] not in ("Termo", "---"):
            termos += [t.strip() for t in cols[2].split(",") if t.strip() and "(" not in t]
    return termos


def testes_por_codigo() -> dict[str, list[str]]:
    """Para cada código citado (`[F3-R01]`), os arquivos de teste que o citam."""
    achados: dict[str, list[str]] = {}
    for pasta, padrao in ONDE_HA_TESTES:
        for arq in (RAIZ / pasta).rglob(padrao):
            if "node_modules" in arq.parts or "target" in arq.parts:
                continue
            try:
                texto = arq.read_text(encoding="utf-8")
            except (UnicodeDecodeError, OSError):
                continue
            for cod in set(CODIGO.findall(texto)):
                achados.setdefault(cod, []).append(str(arq.relative_to(RAIZ)))
    return achados


# --------------------------------------------------------------------------- regras de escrita
def limpar(linha: str) -> str:
    """Tira o que não é texto corrido: código, negrito de rótulo e marcação de lista."""
    linha = re.sub(r"`[^`]*`", "X", linha)  # um trecho de código conta como uma palavra
    linha = re.sub(r"\*\*[^*]+:\*\*", "", linha)  # rótulos ("**Requisito:**")
    linha = re.sub(r"^\s*(\d+\.|[-*])\s+", "", linha)
    return linha.replace("**", "").strip()


def frases(texto: str) -> list[str]:
    """Divide em frases pelo ponto final (sem cortar números como 1.366 ou 2.42)."""
    return [f.strip() for f in re.split(r"(?<=[.!?])\s+(?=[A-ZÁÉÍÓÚÂÊÔÃÕÇ\"“(])", texto) if f.strip()]


def conferir_escrita(fase: Fase, proibidos: list[str]) -> list[str]:
    """As regras 3, 4, 5, 7 e 8 do LEIA-ME no arquivo da fase."""
    erros = []
    em_como_fazer = False
    paragrafo: list[str] = []
    linhas = fase.arquivo.read_text(encoding="utf-8").splitlines()

    def fechar(n: int):
        if len(paragrafo) > MAX_FRASES:
            erros.append(f"{fase.arquivo.name}:{n}: parágrafo com {len(paragrafo)} frases (máximo {MAX_FRASES})")
        paragrafo.clear()

    for n, bruta in enumerate(linhas, 1):
        if bruta.startswith("#") or bruta.startswith("|") or bruta.startswith("```"):
            fechar(n)
            continue
        if not bruta.strip():
            fechar(n)
            continue
        if "**Como fazer:**" in bruta:
            em_como_fazer = True
        elif bruta.startswith("**"):
            em_como_fazer = False
        texto = limpar(bruta)
        if not texto:
            continue
        instrucao = em_como_fazer and re.match(r"^\s*\d+\.", bruta)
        limite = MAX_INSTRUCAO if instrucao else MAX_DESCRICAO
        for f in frases(texto):
            paragrafo.append(f)
            palavras = len(f.split())
            if palavras > limite:
                erros.append(f"{fase.arquivo.name}:{n}: frase com {palavras} palavras (máximo {limite}): {f[:60]}…")
        if instrucao:
            fechar(n)  # cada passo numerado é um parágrafo
        sem_codigo = re.sub(r"`[^`]*`", "", bruta)
        for p in PROIBIDAS:
            if re.search(rf"(?<!\w){p}(?!\w)", sem_codigo, re.I):
                erros.append(f"{fase.arquivo.name}:{n}: palavra vaga ({p})")
        rotulo_fora = re.sub(r"\*\*[^*]+:\*\*", "", sem_codigo)
        for t in proibidos:
            sens = 0 if t[:1].isupper() else re.I
            if re.search(rf"(?<!\w){re.escape(t)}(?!\w)", rotulo_fora, sens):
                erros.append(f"{fase.arquivo.name}:{n}: termo fora do glossário ({t})")
    fechar(len(linhas))
    return erros


# --------------------------------------------------------------------------- commits da fase
def commits_sem_requisito(fase: Fase) -> tuple[list[str], str | None]:
    """Os commits da fase (desde o início) que mudam código sem citar um requisito dela."""
    if not fase.inicio:
        return [], f"a fase {fase.numero} está em andamento sem o commit de início"
    r = subprocess.run(["git", "log", "--format=%H%x00%s%x00%b%x01", f"{fase.inicio}..HEAD"],
                       cwd=RAIZ, capture_output=True, text=True)
    if r.returncode != 0:
        # clone raso (sem o histórico até o início): avisa e não recusa
        return [], f"aviso: sem o histórico desde {fase.inicio}; os commits não foram conferidos"
    ruins = []
    for bloco in filter(None, (b.strip() for b in r.stdout.split("\x01"))):
        hash_, assunto, corpo = (bloco.split("\x00") + ["", ""])[:3]
        mensagem = assunto + "\n" + corpo
        citados = {c for c in CODIGO.findall(mensagem) if c.startswith(f"F{fase.numero}-")}
        if citados or "[fora da fase" in mensagem:
            continue
        arquivos = subprocess.run(["git", "show", "--name-only", "--format=", hash_],
                                  cwd=RAIZ, capture_output=True, text=True).stdout.split()
        if any(a.startswith(PASTAS_DE_CODIGO) for a in arquivos):
            ruins.append(f"{hash_[:7]} {assunto}")
    return ruins, None


# --------------------------------------------------------------------------- conferências
def conferir(fases: list[Fase], testes: dict[str, list[str]]) -> list[str]:
    """Tudo o que `--conferir` recusa."""
    erros = []
    proibidos = nao_use()
    for f in fases:
        erros += conferir_escrita(f, proibidos)
    todos = {c: r for f in fases for c, r in f.requisitos.items()}
    for cod, arqs in sorted(testes.items()):
        r = todos.get(cod)
        if r is None:
            erros.append(f"{cod}: citado em {', '.join(arqs)}, mas não existe em docs/acabamento")
        elif r.situacao != "aceito":
            erros.append(f"{cod}: citado em {', '.join(arqs)}, mas está '{r.situacao}' (só o aceito vale)")
    andamento = [f for f in fases if f.situacao == "em andamento"]
    if len(andamento) > 1:
        erros.append("mais de uma fase em andamento: " + ", ".join(str(f.numero) for f in andamento))
    for f in andamento:
        ruins, aviso = commits_sem_requisito(f)
        if aviso and not aviso.startswith("aviso"):
            erros.append(aviso)
        elif aviso:
            print(aviso)
        erros += [f"commit da fase {f.numero} sem requisito: {c}" for c in ruins]
    for f in fases:
        if f.situacao == "feita":
            erros += [f"fase {f.numero} feita, mas {c} não tem teste" for c in sem_teste(f, testes)]
    return erros


def sem_teste(f: Fase, testes: dict[str, list[str]]) -> list[str]:
    """Os requisitos aceitos da fase que nenhum teste cita."""
    return [c for c, r in f.requisitos.items() if r.situacao == "aceito" and c not in testes]


def relatorio(fases: list[Fase], testes: dict[str, list[str]]):
    """O quadro: cada fase, cada requisito e os testes dele."""
    for f in fases:
        cobertos = sum(1 for c in f.requisitos if c in testes)
        print(f"\nFase {f.numero} ({f.situacao}) — {cobertos} de {len(f.requisitos)} requisitos com teste")
        for c, r in f.requisitos.items():
            onde = ", ".join(testes.get(c, [])) or "—"
            print(f"  {c} [{r.situacao}] {r.titulo}: {onde}")


def conferir_mensagem(fases: list[Fase], arquivo: str) -> int:
    """O gancho `commit-msg`: com uma fase em andamento, o commit que muda código cita um requisito dela."""
    andamento = [f for f in fases if f.situacao == "em andamento"]
    if not andamento:
        return 0
    f = andamento[0]
    mensagem = Path(arquivo).read_text(encoding="utf-8")
    preparados = subprocess.run(["git", "diff", "--cached", "--name-only"], cwd=RAIZ,
                                capture_output=True, text=True).stdout.split()
    if not any(a.startswith(PASTAS_DE_CODIGO) for a in preparados):
        return 0
    if any(c.startswith(f"F{f.numero}-") for c in CODIGO.findall(mensagem)) or "[fora da fase" in mensagem:
        return 0
    print(f"recusado: a fase {f.numero} está em andamento e este commit muda código.")
    print(f"Cite o requisito, por exemplo [F{f.numero}-R01], ou escreva [fora da fase: motivo].")
    return 1


def main() -> int:
    fases = ler_fases()
    if "--mensagem" in sys.argv:
        return conferir_mensagem(fases, sys.argv[sys.argv.index("--mensagem") + 1])
    testes = testes_por_codigo()
    if "--entrega" in sys.argv:
        n = int(sys.argv[sys.argv.index("--entrega") + 1])
        fase = next((f for f in fases if f.numero == n), None)
        if fase is None:
            print(f"não há a fase {n}")
            return 1
        faltam = sem_teste(fase, testes) + conferir(fases, testes)
        for e in faltam:
            print("recusado:", e if " " in e else f"{e} não tem teste")
        print("aprovado" if not faltam else f"{len(faltam)} problema(s)")
        return 1 if faltam else 0
    if "--conferir" in sys.argv:
        erros = conferir(fases, testes)
        for e in erros:
            print("recusado:", e)
        print("aprovado" if not erros else f"{len(erros)} problema(s)")
        return 1 if erros else 0
    relatorio(fases, testes)
    return 0


if __name__ == "__main__":
    sys.exit(main())

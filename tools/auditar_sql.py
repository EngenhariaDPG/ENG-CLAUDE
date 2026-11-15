"""Prepara no PostgreSQL cada SQL literal do código Rust e lista os que o banco rejeita.

Uso: python3 auditar_sql.py <dsn> arquivo.rs...
Resolve constantes `const X: &str = "..."` usadas em format!("{X} ...") e o `SELECT` dos
repositórios em format!("{} WHERE …", Self::SELECT). Trechos com interpolação desconhecida
são pulados.
"""
import re
import sys

import psycopg2

from placeholders import literais  # noqa: E402

dsn, arquivos = sys.argv[1], sys.argv[2:]
consts = {}
selects = {}
fontes = {}
for a in arquivos:
    src = open(a).read()
    fontes[a] = src
    for m in re.finditer(r'const (\w+): &str =\s*"', src):
        ini = m.end() - 1
        for i, f, s in literais(src[ini:ini + 20000]):
            consts[m.group(1)] = s
            break
    # o SELECT de cada repositório: impl Repositorio for X { const SELECT: &'static str = "…" }
    for m in re.finditer(r"impl Repositorio for (\w+) \{.*?const SELECT: &'static str =\s*\"", src, re.S):
        ini = m.end() - 1
        for i, f, s in literais(src[ini:ini + 20000]):
            selects[m.group(1)] = s
            break


def dono(src, ini):
    """O tipo do `impl X {` (ou `impl Trait for X {`) mais próximo antes da posição."""
    achados = list(re.finditer(r"^impl(?:<[^>]*>)? (?:\w+ for )?(\w+) \{", src[:ini], re.M))
    return achados[-1].group(1) if achados else None


def com_self_select(src, ini, fim, s):
    """Troca o `{}` inicial pelo SELECT do repositório quando o argumento é `Self::SELECT`."""
    if not s.startswith("{}") or not re.match(r"[\"#]*\s*,\s*Self::SELECT\b", src[fim:fim + 40]):
        return s
    sel = selects.get(dono(src, ini))
    return sel + s[2:] if sel else s


def rust_str(s):
    s = re.sub(r"\\\n\s*", "", s)  # continuação de linha
    return s.replace('\\"', '"').replace("\\\\", "\\").replace("\\n", "\n").replace("{{", "{").replace("}}", "}")


def resolver(s, prof=0):
    def troca(m):
        nome = m.group(1)
        if nome in consts and prof < 5:
            return resolver(consts[nome], prof + 1)
        return "\x00" + nome + "\x00"
    return re.sub(r"\{([A-Z_][A-Z0-9_]*)\}", troca, s)


con = psycopg2.connect(dsn)
con.autocommit = True
cur = con.cursor()
ok = ruins = pulados = 0
for a in arquivos:
    src = fontes[a]
    for ini, fim, s in literais(src):
        s = com_self_select(src, ini, fim, s)
        bruto = s.lstrip(" \\\n")
        if not re.match(r"(SELECT|INSERT|UPDATE|DELETE|WITH)\b", bruto):
            continue
        sql = rust_str(resolver(s))
        if "\x00" in sql or re.search(r"\{[a-z_][\w.()]*\}|\{\}", sql):
            pulados += 1
            continue
        linha = src.count("\n", 0, ini) + 1
        try:
            cur.execute("DEALLOCATE ALL")
            cur.execute("PREPARE p AS " + sql)
            ok += 1
        except psycopg2.Error as e:
            msg = str(e).splitlines()[0]
            if "could not determine data type of parameter" in msg:
                ok += 1
                continue
            ruins += 1
            print(f"{a}:{linha}: {msg}\n    {sql[:220]}")
print(f"\n{ok} ok, {ruins} rejeitados, {pulados} pulados (interpolação dinâmica)")


# ------------------------------------------------------------------ tipos das colunas calculadas
# O PostgreSQL devolve INTEGER (e não BIGINT) para contas com inteiros e literais.
# Lista as colunas calculadas que saem como integer/smallint/boolean/numeric para conferir o tipo no Rust.
from sqlconv import args as dividir, fechar  # noqa: E402


def lista_select(sql):
    m = re.match(r"\s*SELECT\s+(DISTINCT\s+)?", sql, re.I)
    if not m:
        return None
    n, aspas = 0, False
    for j in range(m.end(), len(sql)):
        c = sql[j]
        if c == "'":
            aspas = not aspas
        elif not aspas and c == "(":
            n += 1
        elif not aspas and c == ")":
            n -= 1
        elif not aspas and n == 0 and re.match(r"\sFROM\s", sql[j:j + 6], re.I):
            return dividir(sql[m.end():j])
    return dividir(sql[m.end():])


print("\n== colunas calculadas: conferir o tipo no Rust")
for a in arquivos:
    src = fontes[a]
    for ini, fim, s in literais(src):
        s = com_self_select(src, ini, fim, s)
        if not re.match(r"\s*SELECT\b", s.lstrip(" \\\n")):
            continue
        sql = rust_str(resolver(s))
        if "\x00" in sql or re.search(r"\{[a-z_][\w.()]*\}|\{\}", sql):
            continue
        try:
            cur.execute("DEALLOCATE ALL")
            cur.execute("PREPARE p AS " + sql)
            cur.execute("SELECT result_types FROM pg_prepared_statements WHERE name='p'")
            tipos = cur.fetchone()[0]
            if isinstance(tipos, str):
                tipos = [t.strip('"') for t in tipos.strip("{}").split(",")]
        except psycopg2.Error:
            continue
        itens = lista_select(sql) or []
        if len(itens) != len(tipos):
            continue
        for k, (item, tipo) in enumerate(zip(itens, tipos)):
            expr = re.sub(r"\s+AS\s+\w+\s*$", "", item.strip(), flags=re.I)
            simples = re.fullmatch(r"(\w+\.)?\w+", expr)
            if tipo in ("integer", "smallint", "boolean") and not simples:
                print(f"{a}:{src.count(chr(10), 0, ini) + 1} col {k}: {tipo:8} {expr[:90]}")

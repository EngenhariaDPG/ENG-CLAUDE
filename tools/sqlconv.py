"""Conversões mecânicas de dialeto MySQL → PostgreSQL dentro dos literais SQL do código Rust.

Uso: python3 sqlconv.py [--aplicar] arquivo.rs...

Trata: IF(), CURDATE(), NOW(), CURRENT_TIMESTAMP(3), INTERVAL n UNIDADE, CAST(... AS SIGNED/
UNSIGNED/CHAR), FIELD(), DATEDIFF(), DATE(), YEAR(), SUBSTRING_INDEX(x,'@',-1), REGEXP, RAND(),
SUM(condição). O resto (upsert, JSON, UPDATE...JOIN) é feito à mão.
"""
import re
import sys

sys.path.insert(0, "/home/claude/tools")
from placeholders import literais  # noqa: E402

SQL = re.compile(r"\b(SELECT|INSERT|UPDATE|DELETE|WHERE|VALUES|SET|FROM|ORDER BY|GROUP BY|INTERVAL|CURDATE)\b")


def fechar(s, i):
    """Índice do ')' que fecha o '(' em s[i]."""
    n, aspas = 0, False
    for j in range(i, len(s)):
        c = s[j]
        if c == "'":
            aspas = not aspas
        elif not aspas and c == "(":
            n += 1
        elif not aspas and c == ")":
            n -= 1
            if n == 0:
                return j
    raise ValueError("parêntese sem fechamento: " + s[i:i + 80])


def args(s):
    """Divide os argumentos de uma chamada pelas vírgulas do nível de cima."""
    out, n, aspas, ini = [], 0, False, 0
    for j, c in enumerate(s):
        if c == "'":
            aspas = not aspas
        elif not aspas and c == "(":
            n += 1
        elif not aspas and c == ")":
            n -= 1
        elif not aspas and n == 0 and c == ",":
            out.append(s[ini:j])
            ini = j + 1
    out.append(s[ini:])
    return out


def trocar_funcao(s, nome, fn):
    pat = re.compile(r"(?<![A-Za-z_.])" + nome + r"\(", re.I)
    while True:
        m = pat.search(s)
        if not m:
            return s
        ab = m.end() - 1
        fe = fechar(s, ab)
        novo = fn(args(s[ab + 1:fe]))
        if novo is None:
            # deixa como está, mas marca para não repetir infinitamente
            s = s[:m.start()] + nome.upper() + "\x00(" + s[ab + 1:]
            continue
        s = s[:m.start()] + novo + s[fe + 1:]


CONDICAO = re.compile(r"(=|<>|!=|<|>|\bIS\b|\bIN\b|\bLIKE\b|\bAND\b|\bOR\b|\bNOT\b)", re.I)


def converter(s):
    s = trocar_funcao(s, "IF", lambda a: f"CASE WHEN {a[0].strip()} THEN {a[1].strip()} ELSE {a[2].strip()} END"
                      if len(a) == 3 else None)
    s = re.sub(r"\bCURDATE\(\)", "CURRENT_DATE", s)
    s = re.sub(r"\bNOW\(\)", "LOCALTIMESTAMP", s)
    s = re.sub(r"\bCURRENT_TIMESTAMP\(3\)", "LOCALTIMESTAMP(3)", s)
    s = re.sub(r"\bINTERVAL (\d+) (DAY|MONTH|YEAR|MINUTE|HOUR|WEEK)\b",
               lambda m: f"INTERVAL '{m.group(1)} {m.group(2).lower()}'", s)
    s = re.sub(r"\bINTERVAL (\$\d+) DAY\b", r"make_interval(days => \1)", s)
    s = re.sub(r"\bINTERVAL (\$\d+) MINUTE\b", r"make_interval(mins => \1)", s)
    s = re.sub(r"\bAS (UN)?SIGNED\)", "AS BIGINT)", s)
    s = re.sub(r"\bAS CHAR\)", "AS TEXT)", s)
    s = trocar_funcao(s, "FIELD", lambda a: f"array_position(ARRAY[{', '.join(x.strip() for x in a[1:])}]::text[], "
                      f"{a[0].strip()}::text)")
    s = trocar_funcao(s, "DATEDIFF", lambda a: f"(CAST({a[0].strip()} AS DATE) - CAST({a[1].strip()} AS DATE))")
    s = trocar_funcao(s, "DATE", lambda a: f"CAST({a[0].strip()} AS DATE)" if len(a) == 1 else None)
    s = trocar_funcao(s, "YEAR", lambda a: f"CAST(EXTRACT(YEAR FROM {a[0].strip()}) AS INTEGER)")
    s = trocar_funcao(s, "MONTH", lambda a: f"CAST(EXTRACT(MONTH FROM {a[0].strip()}) AS INTEGER)")
    s = trocar_funcao(s, "SUBSTRING_INDEX", lambda a: f"split_part({a[0].strip()}, {a[1].strip()}, 2)"
                      if a[2].strip() == "-1" else None)
    s = re.sub(r"\bRAND\(\)", "random()", s)
    s = re.sub(r"\bREGEXP\b", "~", s)
    s = trocar_funcao(s, "SUM", lambda a: f"SUM(CASE WHEN {a[0].strip()} THEN 1 ELSE 0 END)"
                      if len(a) == 1 and CONDICAO.search(a[0]) and not re.search(r"\bCASE\b", a[0], re.I)
                      else None)
    return s.replace("\x00", "")


def main():
    aplicar = "--aplicar" in sys.argv
    for arq in [a for a in sys.argv[1:] if not a.startswith("--")]:
        src = open(arq).read()
        trocas = []
        for ini, fim, s in literais(src):
            if not SQL.search(s):
                continue
            try:
                novo = converter(s)
            except ValueError as e:
                print(f"ERRO {arq}:{src.count(chr(10), 0, ini) + 1}: {e}")
                continue
            if novo != s:
                trocas.append((ini, fim, novo))
                if not aplicar:
                    print(f"--- {arq}:{src.count(chr(10), 0, ini) + 1}\n  {s[:300]}\n  {novo[:300]}")
        if aplicar and trocas:
            for ini, fim, novo in reversed(trocas):
                src = src[:ini] + novo + src[fim:]
            open(arq, "w").write(src)
            print(f"{arq}: {len(trocas)} literais")


if __name__ == "__main__":
    main()

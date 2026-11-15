"""Troca os parâmetros `?` (MySQL) por `$1, $2...` (PostgreSQL) nos literais SQL do código Rust.

Uso: python3 placeholders.py [--aplicar] arquivo.rs...

Cada literal de string é tratado à parte e numerado do 1. Literais que não parecem SQL
são ignorados. Sem --aplicar, só lista os literais que seriam alterados e os suspeitos
(pedaços de SQL com `?` que provavelmente são concatenados a outro trecho).
"""
import re
import sys

SQL = re.compile(r"\b(SELECT|INSERT|UPDATE|DELETE|WHERE|VALUES|SET|AND|OR|FROM|LIMIT|ON CONFLICT|JOIN)\b")
PARAM_CTX = re.compile(r"(=|<|>|,|\(|\bIN|\bLIKE|\bLIMIT|\bOFFSET|\bTHEN|\bELSE|\bAND|\bOR|\bBETWEEN|\bIS|\+|-|\*)\s*\?|\?\s*(,|\)|$|\bAND|\bOR|\bTHEN|\bELSE|\bEND|\bLIMIT|\bOFFSET|\bWHERE|\+|-|\*|=|<|>)")


def literais(src):
    """Gera (inicio, fim, conteudo) de cada literal de string Rust (normal ou raw)."""
    i, n = 0, len(src)
    while i < n:
        ch = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
            continue
        if src.startswith("/*", i):
            j = src.find("*/", i)
            i = n if j < 0 else j + 2
            continue
        if ch == "'":
            # char literal ou lifetime
            m = re.match(r"'(\\.|[^\\'])'", src[i:i + 4]) or re.match(r"'\\u\{[0-9a-fA-F]+\}'", src[i:i + 12])
            i += len(m.group(0)) if m else 1
            continue
        m = re.match(r'b?r(#*)"', src[i:i + 10])
        if m and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")):
            fim = '"' + m.group(1)
            ini = i + len(m.group(0))
            j = src.find(fim, ini)
            yield ini, j, src[ini:j]
            i = j + len(fim)
            continue
        if ch == '"':
            j = i + 1
            while src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            yield i + 1, j, src[i + 1:j]
            i = j + 1
            continue
        i += 1


def numerar(sql):
    """Troca cada `?` fora de aspas simples por $n. Devolve (novo, quantidade)."""
    out, k, aspas = [], 0, False
    for ch in sql:
        if ch == "'":
            aspas = not aspas
        if ch == "?" and not aspas:
            k += 1
            out.append(f"${k}")
        else:
            out.append(ch)
    return "".join(out), k


def main():
    aplicar = "--aplicar" in sys.argv
    arquivos = [a for a in sys.argv[1:] if not a.startswith("--")]
    total = 0
    for arq in arquivos:
        src = open(arq).read()
        trocas = []
        for ini, fim, s in literais(src):
            if "?" not in s or not PARAM_CTX.search(s):
                continue
            if not SQL.search(s):
                print(f"IGNORADO {arq}:{src.count(chr(10), 0, ini) + 1}: {s[:100]!r}")
                continue
            novo, k = numerar(s)
            linha = src.count("\n", 0, ini) + 1
            inicio = s.lstrip(" \\\n")
            if not re.match(r"(SELECT|INSERT|UPDATE|DELETE|WITH|\(SELECT)\b", inicio, re.I):
                print(f"SUSPEITO {arq}:{linha}: {s[:110]!r}")
            trocas.append((ini, fim, novo))
            total += k
        if aplicar:
            for ini, fim, novo in reversed(trocas):
                src = src[:ini] + novo + src[fim:]
            open(arq, "w").write(src)
    print(f"{total} parâmetros")


if __name__ == "__main__":
    main()

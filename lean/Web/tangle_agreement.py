#!/usr/bin/env python3
"""Compare Web.Tangle's tokens with the output of TeX Live's `tangle` program.

    tangle_agreement.py REFERENCE.p REFERENCE.pool OURS.p OURS.pool

The reference folds constant sums as it prints (`20+1` becomes `21`) and may
run a word into the next line. Both sides are therefore folded the same way
before they are compared. The pools must be identical byte for byte.
"""
import re
import sys

TOKEN = re.compile(
    r"\{[^}]*\}|'(?:[^'\n]|'')*'|\d+\.\d+|\d+|[A-Za-z_]\w*|:=|<>|<=|>=|\.\.|\S")


def reference(text):
    return [t for t in TOKEN.findall(text) if t[0] != "{"]


def fold(tokens):
    """Evaluate each run of signed integers, the way TANGLE's `send_val` does."""
    out, i, n = [], 0, len(tokens)

    def number(k):
        return k < n and tokens[k].isdigit() or k < n and re.fullmatch(r"-\d+", tokens[k])

    # `a - 1` and `a + -1` are one term each; a term next to `*`, `/`, `div` or
    # `mod` is left alone.
    tight = {"*", "/", "div", "mod"}
    while i < n:
        total, j, terms = 0, i, 0
        signed = False
        while True:
            k, sign = j, 1
            seen = False
            while k < n and tokens[k] in "+-" and (terms or signed or k == j or seen):
                sign = -sign if tokens[k] == "-" else sign
                seen = True
                k += 1
            if terms and not seen:
                break
            if not number(k) or (k + 1 < n and tokens[k + 1] in tight):
                break
            total += sign * int(tokens[k])
            signed = signed or (seen and not terms)
            terms += 1
            j = k + 1
        before = out[-1] if out else ""
        if terms and before not in tight:
            if signed and (re.fullmatch(r"\w+|[)\]^']", before) and before not in KEYWORDS):
                out.append("+" if total >= 0 else "-")
                out.append(str(abs(total)))
            else:
                out.append(str(total))
            i = j
        else:
            out.append(tokens[i])
            i += 1
    return out


KEYWORDS = {"to", "downto", "of", "then", "else", "until", "while", "if", "do",
            "and", "or", "not", "case", "begin", "repeat", "goto"}


def main():
    ref_p, ref_pool, our_p, our_pool = sys.argv[1:5]
    a = fold(reference(open(ref_p, encoding="latin-1").read()))
    b = fold(open(our_p, encoding="utf-8").read().splitlines())
    for i, (x, y) in enumerate(zip(a, b)):
        if x != y:
            sys.exit(f"token {i} differs\n  reference: {' '.join(a[i-8:i+12])}"
                     f"\n  ours:      {' '.join(b[i-8:i+12])}")
    if len(a) != len(b):
        sys.exit(f"{len(a)} reference tokens, {len(b)} of ours")
    if ref_pool != "-":
        if open(ref_pool, "rb").read() != open(our_pool, "rb").read():
            sys.exit("the string pools differ")
    print(f"{len(a)} tokens agree")


main()

"""Genera casos de prueba con python-stdnum, una implementación independiente.

Uso: python3 -m pip install python-stdnum==2.2 && python3 scripts/gen_fixtures.py

Cada línea del archivo de salida es `numero,esperado` (1 válido, 0 inválido).
Los números son aleatorios (semilla fija) y no corresponden a personas reales
conocidas; se usan solo para comparar el algoritmo de dígito verificador.
"""

import random
from pathlib import Path

from stdnum.br import cnpj, cpf
from stdnum.pe import cui, ruc

OUT = Path(__file__).resolve().parent.parent / "crates/latam-pii/tests/fixtures"
rng = random.Random(20261228)


def digits(n):
    return "".join(rng.choice("0123456789") for _ in range(n))


def write(name, rows):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text("".join(f"{n},{int(v)}\n" for n, v in rows))


def pe_ruc():
    rows = []
    for _ in range(500):
        n = rng.choice(["10", "15", "17", "20"]) + digits(9)
        rows.append((n, ruc.is_valid(n)))
        body = n[:10]
        good = body + ruc.calc_check_digit(body)
        rows.append((good, ruc.is_valid(good)))
    for _ in range(50):
        n = rng.choice(["11", "12", "30", "99"]) + digits(9)
        rows.append((n, ruc.is_valid(n)))
    write("pe_ruc.csv", rows)


def pe_dni():
    rows = []
    for _ in range(500):
        body = digits(8)
        num, letter = cui.calc_check_digits(body)
        rows.append((body + num, True))
        rows.append((body + letter, True))
        wrong = rng.choice([c for c in "0123456789ABCDEFGHIJK" if c not in (num, letter)])
        rows.append((body + wrong, cui.is_valid(body + wrong)))
    write("pe_dni.csv", rows)


def br_cpf():
    rows = []
    for _ in range(500):
        n = digits(11)
        rows.append((n, cpf.is_valid(n)))
        body = digits(9)
        rows.append((body + cpf._calc_check_digits(body), True))
    write("br_cpf.csv", rows)


def br_cnpj():
    rows = []
    alnum = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    for _ in range(500):
        n = digits(14)
        rows.append((n, cnpj.is_valid(n)))
        body = digits(12)
        rows.append((body + cnpj.calc_check_digits(body), True))
        # CNPJ alfanumérico (desde julio de 2026).
        body = "".join(rng.choice(alnum) for _ in range(12))
        good = body + cnpj.calc_check_digits(body)
        rows.append((good, cnpj.is_valid(good)))
        bad = good[:-1] + str((int(good[-1]) + 1) % 10)
        rows.append((bad, cnpj.is_valid(bad)))
    write("br_cnpj.csv", rows)


if __name__ == "__main__":
    pe_ruc()
    pe_dni()
    br_cpf()
    br_cnpj()

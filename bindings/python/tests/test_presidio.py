"""Pruebas del reconocedor para Presidio. Todos los números son inventados."""

import pytest

pytest.importorskip("presidio_analyzer")

from presidio_analyzer import RecognizerRegistry  # noqa: E402

from latam_pii.presidio import LatamPiiRecognizer  # noqa: E402


def test_reconoce_documentos_con_posiciones_de_presidio():
    r = LatamPiiRecognizer()
    texto = "Señor Núñez, DNI 12345678 y RUC 20123456786."
    results = r.analyze(texto, entities=[])
    assert [(x.entity_type, texto[x.start : x.end]) for x in results] == [
        ("PE_DNI", "12345678"),
        ("PE_RUC", "20123456786"),
    ]
    assert all(0 < x.score <= 1 for x in results)


def test_filtra_por_entidades():
    r = LatamPiiRecognizer()
    results = r.analyze("DNI 12345678 y RUC 20123456786", entities=["PE_RUC"])
    assert [x.entity_type for x in results] == ["PE_RUC"]


def test_se_registra_en_presidio():
    registry = RecognizerRegistry(supported_languages=["es"])
    registry.add_recognizer(LatamPiiRecognizer(countries=["PE", "BR"]))
    entidades = registry.get_supported_entities(languages=["es"])
    assert "PE_DNI" in entidades and "BR_CPF" in entidades

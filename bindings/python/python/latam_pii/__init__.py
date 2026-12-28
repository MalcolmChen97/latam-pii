"""Detecta y oculta documentos de identidad latinoamericanos antes de enviar texto a un modelo de IA.

Ejemplo:
    >>> import latam_pii
    >>> r = latam_pii.Detector().redact("Mi DNI es 12345678")
    >>> r.text
    'Mi DNI es [PE_DNI_1]'
    >>> r.vault.restore("Tu DNI [PE_DNI_1] quedó registrado")
    'Tu DNI 12345678 quedó registrado'
    >>> latam_pii.is_valid("PE_RUC", "20123456786")
    True
"""

from ._latam_pii import Detector, Finding, Redaction, Vault, __version__, countries, is_valid

__all__ = [
    "Detector",
    "Finding",
    "Redaction",
    "Vault",
    "countries",
    "detect",
    "is_valid",
    "redact",
    "__version__",
]

_default = None


def _detector():
    global _default
    if _default is None:
        _default = Detector()
    return _default


def redact(text: str, style: str = "placeholder") -> Redaction:
    """Oculta los documentos con el detector por defecto (todos los países)."""
    return _detector().redact(text, style)


def detect(text: str) -> list:
    """Busca documentos con el detector por defecto (todos los países)."""
    return _detector().detect(text)

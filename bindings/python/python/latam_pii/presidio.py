"""Reconocedor para Microsoft Presidio.

Permite sumar los documentos latinoamericanos a un `AnalyzerEngine` que ya usas:

    from presidio_analyzer import AnalyzerEngine
    from latam_pii.presidio import LatamPiiRecognizer

    analyzer = AnalyzerEngine(supported_languages=["es"])  # con tu motor de NLP en español
    analyzer.registry.add_recognizer(LatamPiiRecognizer())
    analyzer.analyze("Mi DNI es 12345678", language="es")

Las entidades se llaman como los códigos de la librería (`PE_DNI`, `BR_CPF`, `MX_CURP`…).
Requiere `pip install presidio-analyzer`.
"""

from typing import List, Optional

from presidio_analyzer import AnalysisExplanation, EntityRecognizer, RecognizerResult

from ._latam_pii import Detector

__all__ = ["LatamPiiRecognizer"]


class LatamPiiRecognizer(EntityRecognizer):
    """Reconocedor de Presidio que usa el detector de latam-pii (núcleo en Rust)."""

    def __init__(
        self,
        countries: Optional[List[str]] = None,
        kinds: Optional[List[str]] = None,
        min_confidence: float = 0.5,
        supported_language: str = "es",
        name: str = "LatamPiiRecognizer",
    ):
        self._detector = Detector(countries=countries, kinds=kinds, min_confidence=min_confidence)
        super().__init__(
            supported_entities=self._detector.kinds(),
            name=name,
            supported_language=supported_language,
        )

    def load(self) -> None:
        """No hay nada que cargar: los patrones se compilan al crear el detector."""

    def analyze(self, text: str, entities: List[str], nlp_artifacts=None) -> List[RecognizerResult]:
        wanted = set(entities or [])
        results = []
        for f in self._detector.detect(text):
            if wanted and f.kind not in wanted:
                continue
            explanation = AnalysisExplanation(
                recognizer=self.name,
                original_score=f.confidence,
                textual_explanation=(
                    f"{f.kind}: dígito verificador {'válido' if f.checksum_valid else 'no comprobado'}, "
                    f"{'con' if f.has_context else 'sin'} palabra clave cerca"
                ),
            )
            results.append(
                RecognizerResult(
                    entity_type=f.kind,
                    start=f.start,
                    end=f.end,
                    score=f.confidence,
                    analysis_explanation=explanation,
                    recognition_metadata={
                        RecognizerResult.RECOGNIZER_NAME_KEY: self.name,
                        RecognizerResult.RECOGNIZER_IDENTIFIER_KEY: self.id,
                    },
                )
            )
        return results

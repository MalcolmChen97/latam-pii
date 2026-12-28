#!/usr/bin/env bash
# Crea en GitHub una issue por cada archivo de docs/issues/ (salvo README.md).
# Úsalo una sola vez, cuando el repositorio sea público:
#   gh auth login
#   scripts/crear_issues.sh
# Para ver qué haría sin crear nada: scripts/crear_issues.sh --prueba
set -euo pipefail

cd "$(dirname "$0")/.."
prueba=false
[[ "${1:-}" == "--prueba" ]] && prueba=true

if ! $prueba; then
  gh label create "nuevo país" --color 0E8A16 --description "Agregar documentos de un país" 2>/dev/null || true
  gh label create "good first issue" --color 7057ff 2>/dev/null || true
fi

for archivo in docs/issues/*.md; do
  [[ "$(basename "$archivo")" == "README.md" ]] && continue
  titulo=$(sed -n 's/^<!-- título: \(.*\) -->$/\1/p' "$archivo")
  if [[ -z "$titulo" ]]; then
    echo "Sin título en $archivo, lo salto" >&2
    continue
  fi
  if $prueba; then
    echo "Crearía: $titulo"
  else
    gh issue create --title "$titulo" --body-file "$archivo" --label "nuevo país" --label "good first issue"
  fi
done

#!/bin/bash
# Run from src-python/
source .venv/bin/activate
pip install pyinstaller

pyinstaller \
  --onefile \
  --name sidecar \
  --hidden-import essentia \
  --hidden-import essentia.standard \
  --collect-all essentia \
  --distpath ../src-tauri/binaries \
  sidecar.py

echo "Built: ../src-tauri/binaries/sidecar"
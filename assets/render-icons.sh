#!/bin/sh
# Build standard desktop icon sizes from the vector asset.
set -eu
cd "$(dirname "$0")"
rsvg-convert -w 512 -h 512 aula-studio.svg -o aula-studio.png
magick aula-studio.png -define icon:auto-resize=256,128,64,48,32,24,16 -strip aula-studio.ico

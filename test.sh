#!/bin/bash
# test.sh 0 1.4 20.8 ... -> qq0.jpg with only these seconds (max 16 per sheet); quick check after a small change
cd /home/claude/g; eval "$(sed -n 4p build.sh)"; python3 sheet.py qq "$@" 2>&1 | grep -v -e THREE -e "GL Driver"

#!/usr/bin/env bash
# What the lexer, parser, desugaring and type checker make of the lines
# of docs/all-about-functions.md: each line of shapes.txt is a xetal
# command (lex, parse, fmt, core, type) and an expression.
set -u
while read -r cmd e; do
    echo "== xetal $cmd -e \"$e\""
    ./target/debug/xetal "$cmd" -e "$e" 2>&1
done < reg/fixtures/functions/shapes.txt

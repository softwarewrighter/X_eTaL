#!/usr/bin/env bash
# The component workspaces under components/, in dependency order.
# Sourced by the other scripts; prints one name per line when run.
COMPONENTS=(base syntax expand lookup macro core render view types eval hof search radix bits draw system axes step debug explore console tui debugtui exploretui line docexpand doc docsearch codecheck lint complete xtln cli katex webdebug webexplore libdev web rosetta)
if [ "${BASH_SOURCE[0]}" = "$0" ]; then
    printf '%s\n' "${COMPONENTS[@]}"
fi

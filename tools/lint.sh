#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin" "$HOME/.local/go/bin" "$HOME/go/bin"; do
    PATH="$PATH:$place"
done
export PATH LC_ALL=C.UTF-8
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/lint-cache}"
export GOMAXPROCS=2
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# File discovery is required even when selection would otherwise be empty.
command -v git >/dev/null 2>&1 || { echo "lint: required tool git is not installed" >&2; exit 1; }

changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
    C_INC="-I capi/include"
    C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
    for f in $C_FILES; do
        gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null || return 1
    done
    for h in $(files capi 'include/*.h'); do
        echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c - || return 1
        echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ - || return 1
    done
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

type_check() {
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -f tools/lint/tsconfig.lint.json ]; then tsc -p tools/lint/tsconfig.lint.json || return 1; fi
    type_check wasm
}

lint_go() {
    export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
    gofmt -l go > "$OUT/gofmt" || return 1
    [ ! -s "$OUT/gofmt" ] || { cat "$OUT/gofmt"; return 1; }
    for tool in gofumpt goimports; do
        "$tool" -l go > "$OUT/format" || return 1
        [ ! -s "$OUT/format" ] || { cat "$OUT/format"; return 1; }
    done
    (cd go && go vet ./... && staticcheck ./... && golangci-lint run ./...)
}

lint_ada() {
    export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
    ADA_OBJ="$OUT/ada"
    gnatformat --check -P ada/ricemath_phys_stats.gpr -XADA_OBJ_DIR="$ADA_OBJ" || return 1
    gnatformat --check -P ada/tests/ricemath_phys_stats_tests.gpr -XADA_OBJ_DIR="$ADA_OBJ" || return 1
    gnatcheck -P ada/ricemath_phys_stats.gpr -XADA_OBJ_DIR="$ADA_OBJ" -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostic" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostic" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
    for f in $(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL'); do
        perl -Iperl/lib -c "$f" || return 1
        case "$f" in *.pm)
            pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_output"; return 1; }
            if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then printf '%s\n' "$pod_output"; return 1; fi ;;
        esac
        perltidy --profile=perl/.perltidyrc -st "$f" > "$OUT/tidy" || return 1
        diff -u "$f" "$OUT/tidy" || return 1
    done
    perlcritic --profile perl/.perlcriticrc $(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL')
}

lint_matlab() {
    mh_style matlab/ || return 1
    mh_lint matlab/ || return 1
    mh_metric --ci matlab/ || return 1
    MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
    MATLAB_SYS=$(mkoctfile -p OCTINCLUDEDIR) || return 1
    MATLAB_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
    gcc -std=c99 $MATLAB_WARN $MATLAB_INC -isystem "$MATLAB_SYS" -c matlab/src/mex_core.c -o /dev/null || return 1
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYS" || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --include="$MATLAB_SYS/mex.h" matlab/src/mex_core.c
}

lint_excel() {
    PATH="$JS/.bin:$PATH"
    tsc -p excel/tsconfig.json --noEmit || return 1
    tsc --noEmit --strict --target ES2022 --module ESNext --moduleResolution Bundler --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --types node --typeRoots "$JS/@types" excel/tests/*.ts || return 1
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
    prettier --config excel/package.json --check excel
}

lint_excel_xll() {
    XLL_CC=x86_64-w64-mingw32-gcc
    XLL_SYS=$($XLL_CC -print-file-name=libkernel32.a) || return 1
    XLL_SYS=$(cd "$(dirname "$XLL_SYS")/../include" && pwd) || return 1
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS" || return 1
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
}

lint_kotlin() {
    # Reuse the Java classes already checked by --all.
    if [ ! -d "$OUT/java" ]; then lint_java || return 1; fi
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/kotlin" $(files kotlin 'src/main/*.kt')
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    for f in $(files swift '*.swift'); do swiftc -frontend -parse -warnings-as-errors "$f" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function=$language
    [ "$language" != excel-xll ] || function=excel_xll
    (lint_"$function") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"

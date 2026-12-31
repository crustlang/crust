#!/bin/bash
# Runs the language tests with a rustc that reads .crs files and prints one line per file.
#   features/NN_name.crs  (and ../examples/*.crs, ../examples/{procedural,object_oriented,functional}/<theme>/*.crs) first line "// expect: a|b|c": compiled, run, and its output lines compared
#   ../examples/syntax/NN_name.crs   the same, and it must build with no warning at all: these are the files a
#                         reader meets first
#   ../GUIDE.md           every ```crust block of the guide for AI models is such a program too, with no warning
#   errors/eNN_name.crs   first line "// error: word": the compiler must stop, its first error naming the word;
#                         lines "// fix: text" right after it each ask for that text in what it suggests
#   ../examples/parser/stepNN   the parser as it stood at each step: it must build with no warning at all and
#                         read its own sample.txt (the examples are the evidence, so they stay clean)
#   fmt/NN_name.crs       crustfmt must lay it out as NN_name.expected.crs; the hand-written files must already be laid out
# The rustc is $RUSTC, or the fork's latest build when it is not set:
#   bash tests/run.sh                                  the fork just built
#   RUSTC=/path/to/toolchain/bin/rustc bash crust/tests/run.sh   a toolchain unpacked from a release
# 언어 시험을 돌린다. 파일마다 한 줄: ok, 출력이 다름(DIFF), 컴파일 실패(FAIL), 막혀야 하는데 통과(MISS),
# 막혔지만 메시지가 다름(VAGUE).
set -u
# The error tests look for Korean words, so the messages come in Korean whatever the system says.
export CRUST_LANG=ko
HERE="$(cd "$(dirname "$0")" && pwd)"
RUSTC="${RUSTC:-$(cd "${HERE}/../.." && pwd)/build/host/stage1/bin/rustc}"
# The cargo next to that rustc (a release has one), or the one on the PATH (any cargo builds the macros).
CARGO="$(dirname "${RUSTC}")/cargo"
[ -x "${CARGO}" ] || CARGO="cargo"
if ! command -v "${CARGO}" > /dev/null; then
    echo "no cargo next to ${RUSTC} or on the PATH: put the release's crust-toolchain/bin first on the PATH" >&2
    exit 1
fi
OUT="${HERE}/.out"
MACROS="${HERE}/../macros"
mkdir -p "${OUT}"

# xen-macros (xprintln! …) built by this very rustc: a proc macro must come from the compiler that
# loads it. cargo is called directly, not through rustup, so it keeps this rustc's own libraries.
# xen-macros 는 이 rustc 로 빌드한다. rustup 을 거치지 않고 cargo 를 바로 불러야 이 rustc 의 라이브러리를 쓴다.
(cd "${MACROS}" && env -u LD_LIBRARY_PATH RUSTC="${RUSTC}" "${CARGO}" build -q --release --target-dir "${OUT}/macros") || exit 1
LIB="${OUT}/macros/release/libxen_macros.so"

# The programs of the guide for AI models (crust/GUIDE.md), each ```crust block written out as a file of its own:
# what the guide tells a model to write must be what the compiler takes. Files of an earlier run are emptied
# first, and an empty one is passed over below (the guide may have fewer blocks now).
# AI 용 안내서의 프로그램들. ```crust 블록마다 파일 하나로 꺼낸다. 안내서가 쓰라고 한 대로 컴파일돼야 한다.
mkdir -p "${OUT}/guide"
for old in "${OUT}"/guide/*.crs; do
    [ -e "${old}" ] && : > "${old}"
done
awk -v dir="${OUT}/guide" '/^```crust$/ { n++; file = sprintf("%s/%02d.crs", dir, n); printf "" > file; inside = 1; next }
    /^```$/ { inside = 0 }
    inside { print >> file }' "${HERE}/../GUIDE.md"

# The single-file examples run the same way, so they keep working.
for file in "${HERE}"/features/*.crs "${HERE}"/../examples/*.crs "${HERE}"/../examples/syntax/*.crs "${OUT}"/guide/*.crs "${HERE}"/../examples/{procedural,object_oriented,functional}/*/*.crs; do
    [ -s "${file}" ] || continue
    name="$(basename "${file}" .crs)"
    # The syntax examples are built with their warnings shown, and one warning is a failure.
    # 문법 예제는 경고를 숨기지 않고 빌드하고, 경고가 하나라도 나오면 실패다.
    quiet="-A warnings"
    case "${file}" in
        */examples/syntax/*) quiet=""; name="syntax-${name}" ;;
        */.out/guide/*) quiet=""; name="guide-${name}" ;;
    esac
    # The style examples share their file names: the style goes in front, procedural-calculator.
    # 스타일 예제는 파일 이름이 같아서 스타일을 앞에 붙인다.
    style="$(echo "${file}" | sed -n 's#.*/examples/\(procedural\|object_oriented\|functional\)/.*#\1#p')"
    [ -n "${style}" ] && name="${style}-${name}"
    want="$(head -1 "${file}" | sed 's#^// expect: ##')"
    if ! "${RUSTC}" --edition 2024 ${quiet} --extern "xen_macros=${LIB}" "${file}" -o "${OUT}/${name}" > "${OUT}/${name}.log" 2>&1; then
        first="$(grep -m1 -E '^error' -A2 "${OUT}/${name}.log" | tr '\n' ' ' | tr -s ' ' | cut -c1-150)"
        echo "FAIL ${name}: ${first}"
        continue
    fi
    if [ -z "${quiet}" ] && [ -s "${OUT}/${name}.log" ]; then
        echo "WARN ${name}: $(grep -m1 -E '^warning' "${OUT}/${name}.log" | cut -c1-120)"
        continue
    fi
    got="$(timeout 5 "${OUT}/${name}" 2>&1 | paste -sd '|')"
    if [ "${got}" == "${want}" ]; then
        echo "ok   ${name}"
    else
        echo "DIFF ${name}: want [${want}] got [${got}]"
    fi
done

# The parser, step by step (examples/parser): every step builds with today's compiler, with no warning, and runs
# on its own sample.txt. Warnings are not hidden here: a warning in an example is a failure.
# 단계별 파서 예제. 단계마다 지금 컴파일러로 경고 없이 빌드되고 제 sample.txt 를 읽어야 한다. 여기서는 경고를
# 숨기지 않는다. 예제의 경고는 실패다.
for step in "${HERE}"/../examples/parser/step*/; do
    name="parser-$(basename "${step}")"
    if ! (cd "${step}" && "${RUSTC}" --edition 2024 --extern "xen_macros=${LIB}" src/main.crs -o "${OUT}/${name}") > "${OUT}/${name}.log" 2>&1; then
        first="$(grep -m1 -E '^error' -A2 "${OUT}/${name}.log" | tr '\n' ' ' | tr -s ' ' | cut -c1-150)"
        echo "FAIL ${name}: ${first}"
    elif [ -s "${OUT}/${name}.log" ]; then
        echo "WARN ${name}: $(grep -c -E '^warning' "${OUT}/${name}.log") warnings, first: $(grep -m1 -E '^warning' "${OUT}/${name}.log" | cut -c1-110)"
    elif ! (cd "${step}" && timeout 5 "${OUT}/${name}" > "${OUT}/${name}.out" 2>&1); then
        echo "FAIL ${name}: it did not run on its sample.txt"
    else
        echo "ok   ${name}"
    fi
done

for file in "${HERE}"/errors/*.crs; do
    name="$(basename "${file}" .crs)"
    word="$(head -1 "${file}" | sed 's#^// error: ##')"
    if "${RUSTC}" --edition 2024 -A warnings "${file}" -o "${OUT}/${name}" > "${OUT}/${name}.log" 2>&1; then
        echo "MISS ${name}: compiled, but should stop on ${word}"
        continue
    fi
    first="$(grep -m1 -E '^error' "${OUT}/${name}.log" | cut -c1-150)"
    missing=""
    while IFS= read -r fix; do
        grep -qF -- "${fix}" "${OUT}/${name}.log" || missing="${missing:-${fix}}"
    done < <(sed -n '2,$ { s#^// fix: ##p; t; q }' "${file}")
    if [ -n "${missing}" ]; then
        echo "NOFIX ${name}: no suggestion with [${missing}]"
    elif grep -m1 -E '^error' "${OUT}/${name}.log" | grep -q -- "${word}"; then
        echo "ok   ${name}: ${first}"
    else
        echo "VAGUE ${name}: ${first}"
    fi
done

# Our parser's own messages in the four languages: Korean and English are written in the source, Chinese and
# Japanese come out of rustc's tables (compiler/rustc_errors/lang). One error is asked for in each language, and
# the tables must have every message of the parser (crust/tools/parser-messages.mjs check).
# 우리 파서의 메시지 네 언어. 한국어와 영어는 소스에, 중국어와 일본어는 rustc 의 번역 표에 있다.
# 언어마다 에러 하나를 확인하고, 표에 파서의 메시지가 빠짐없이 있는지 본다.
NODE="${NODE:-$(command -v node || ls -d "${HOME}"/.nvm/versions/node/*/bin/node 2> /dev/null | tail -1)}"
for pair in "ko:if let 은 쓰지 않습니다" "en:if let is not used" "zh:不使用 if let" "ja:if let は使われません"; do
    lang="${pair%%:*}"
    if CRUST_LANG="${lang}" "${RUSTC}" --edition 2024 "${HERE}/errors/e47_if_let.crs" -o "${OUT}/lang-${lang}" 2>&1 | grep -qF -- "error: ${pair#*:}"; then
        echo "ok   lang-${lang}: ${pair#*:}"
    else
        echo "FAIL lang-${lang}: the error does not say [${pair#*:}]"
    fi
done
if "${NODE}" "${HERE}/../tools/parser-messages.mjs" check > "${OUT}/lang-tables.log" 2>&1; then
    echo "ok   lang-tables: $(tail -1 "${OUT}/lang-tables.log")"
else
    echo "FAIL lang-tables: $(head -1 "${OUT}/lang-tables.log")"
fi

# Rust brought over by the converter (examples/from-rust, also shown on wordpedia.net/crust): each .rs is converted
# again and must give its .crs word for word, and both must print the same.
# 변환기로 옮긴 Rust 예제. .rs 를 다시 바꾸면 .crs 와 똑같아야 하고, 둘의 출력도 같아야 한다.
NODE="${NODE:-$(command -v node || ls -d "${HOME}"/.nvm/versions/node/*/bin/node 2> /dev/null | tail -1)}"
for file in "${HERE}"/../examples/from-rust/*.rs; do
    name="from-rust/$(basename "${file}" .rs)"
    base="${file%.rs}"
    out="${OUT}/$(basename "${base}")"
    if ! "${RUSTC}" -Zunpretty=crs --edition 2024 "${file}" > "${out}.crs" 2> "${out}.log"; then
        echo "FAIL ${name}: the converter stopped"
        continue
    fi
    # The converter sees no types: the reference marks rustc asks for (&auto x) are written in after it.
    # 변환기는 타입을 모른다: rustc 가 요구하는 참조 표시(&auto x)는 변환 뒤에 넣는다.
    CRUST_TMP="${OUT}" "${NODE}" "${HERE}/mark-refs.mjs" "${RUSTC}" "${out}.crs"
    if ! cmp -s "${out}.crs" "${base}.crs"; then
        echo "DIFF ${name}: the converter now writes it differently (diff ${out}.crs ${base}.crs)"
        continue
    fi
    if ! "${RUSTC}" --edition 2024 -A warnings "${file}" -o "${out}.rsbin" > "${out}.log" 2>&1 \
        || ! "${RUSTC}" --edition 2024 -A warnings "${base}.crs" -o "${out}.crsbin" > "${out}.log" 2>&1; then
        echo "FAIL ${name}: $(grep -m1 -E "^error" "${out}.log" | cut -c1-150)"
        continue
    fi
    if [ "$(timeout 5 "${out}.rsbin" 2>&1)" == "$(timeout 5 "${out}.crsbin" 2>&1)" ]; then
        echo "ok   ${name}"
    else
        echo "DIFF ${name}: the .rs and the .crs print differently"
    fi
done

# crustfmt (rustc -Zunpretty=crs on a .crs file): each fmt/NN.crs must come out as its fmt/NN.expected.crs, and
# every hand-written .crs here must already be laid out as crustfmt lays it (Crust fmt --check).
# crustfmt: fmt/NN.crs 를 넣으면 fmt/NN.expected.crs 가 나와야 하고, 손으로 쓴 .crs 는 이미 crustfmt 의 모양이어야 한다.
for file in "${HERE}"/fmt/*.crs; do
    case "${file}" in *.expected.crs) continue ;; esac
    name="fmt/$(basename "${file}" .crs)"
    if "${RUSTC}" -Zunpretty=crs --edition 2024 "${file}" 2> /dev/null | cmp -s - "${file%.crs}.expected.crs"; then
        echo "ok   ${name}"
    else
        echo "DIFF ${name}: crustfmt now lays it out differently"
    fi
done
untidy=0
for file in "${HERE}"/features/*.crs "${HERE}"/../examples/*.crs "${HERE}"/../examples/syntax/*.crs "${OUT}"/guide/*.crs "${HERE}"/../examples/{procedural,object_oriented,functional}/*/*.crs; do
    [ -s "${file}" ] || continue
    if ! "${RUSTC}" -Zunpretty=crs --edition 2024 "${file}" 2> /dev/null | cmp -s - "${file}"; then
        echo "DIFF fmt: ${file#"${HERE}"/} is not laid out as crustfmt lays it"
        untidy=1
    fi
done
[ "${untidy}" == 0 ] && echo "ok   fmt: the hand-written files are laid out as crustfmt lays them"

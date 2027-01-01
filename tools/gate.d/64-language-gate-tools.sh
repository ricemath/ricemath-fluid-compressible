printf '\n== %s\n' "Language gate scripts: a missing tool stops the script and is named"
# Rule LIB-GAT-02: a missing tool fails the gate and is named; no step prints a skipped line.
# Each language script must stop with "MISSING TOOL: TOOL" and status 1 when its tool is absent.
lgt_root=$(pwd)
lgt_bin="$lgt_root/target/language-gate-tools/bin"
mkdir -p "$lgt_bin"
for lgt_prog in bash dirname readlink; do
  ln -sf "$(command -v "$lgt_prog")" "$lgt_bin/$lgt_prog"
done

lgt_red=0
for lgt_entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
  lgt_script=${lgt_entry%%:*}
  lgt_tool=${lgt_entry#*:}
  lgt_status=0
  lgt_out=$(PATH="$lgt_bin" "$lgt_bin/bash" "$lgt_root/$lgt_script/gate.sh" 2>&1) || lgt_status=$?
  if [ "$lgt_status" -ne 1 ]; then
    echo "language gate tools: $lgt_script/gate.sh ends with status $lgt_status, not 1" >&2
    lgt_red=1
  fi
  if ! printf '%s\n' "$lgt_out" | grep -qx "MISSING TOOL: $lgt_tool"; then
    echo "language gate tools: $lgt_script/gate.sh does not print MISSING TOOL: $lgt_tool" >&2
    lgt_red=1
  fi
done

if grep -n 'S[K]IPPED' "$lgt_root"/kotlin/gate.sh "$lgt_root"/php/gate.sh "$lgt_root"/swift/gate.sh "$lgt_root"/vb/gate.sh; then
  echo "language gate tools: a language gate script has a skipped check" >&2
  lgt_red=1
fi

if [ "$lgt_red" -ne 0 ]; then
  exit 1
fi
echo "Language gate tools: the four language scripts stop on a missing tool"

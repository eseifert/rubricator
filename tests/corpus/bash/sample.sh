#!/usr/bin/env bash
# A sample that tries the corners of shell scripts.
set -euo pipefail

readonly NAME="world"
declare -A map=([key]=value [other]="two words")
array=(one "two three" 'four')

greet() {
    local who=${1:-$NAME}
    echo "Hello, ${who^^}! $((1 + 2 * 3)) ${#array[@]} ${array[1]}"
    printf '%s\n' "$@" >&2
}

if [[ -f /etc/os-release && $NAME != "" ]]; then
    source /etc/os-release
elif [ "$#" -gt 0 ]; then
    greet "$1"
else
    : nothing
fi

for i in {1..3} $(seq 4 5) `date +%s`; do
    case "$i" in
        1|2) echo one or two ;;
        *) continue ;;
    esac
done

while read -r line; do echo "$line"; done < <(ls -la)

cat <<EOF
Here $NAME and $(whoami)
EOF

cat <<-'RAW'
	no $expansion here
	RAW

x=$(( 0x1F + 010 ))
echo $'escaped\tstring' "nested \"quotes\"" ~/path \$literal
trap 'echo bye' EXIT
exit 0

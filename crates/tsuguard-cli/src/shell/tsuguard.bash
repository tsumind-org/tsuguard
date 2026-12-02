# Tsu Guard - tích hợp bash (S3 dòng lệnh, S5 phát hành). Sinh bởi `tsuguard shell init bash`.
# Gỡ: `tsuguard uninstall --shell bash`. Tắt tạm trong phiên: `export TSUGUARD_SHELL=off`.
# Dòng lệnh chứa secret ⇒ cảnh báo + xoá khỏi lịch sử (không ghi vào HISTFILE). Dòng lệnh chỉ đi qua stdin tới
# tsuguard cục bộ, không lưu, không gửi đi đâu (PRIVACY.md).
[[ $- == *i* ]] || return 0
[[ -n ${__TSUGUARD_SHELL_LOADED-} ]] && return 0
__TSUGUARD_SHELL_LOADED=1
__tsuguard_bin=@TSUGUARD@
__tsuguard_armed=
__tsuguard_last=

# Chạy một lần mỗi dòng lệnh, trước khi lệnh chạy (bẫy DEBUG, vũ trang lại ở mỗi dấu nhắc).
__tsuguard_preexec() {
    [[ -n $__tsuguard_armed ]] || return 0
    __tsuguard_armed=
    [[ -n ${COMP_LINE-} || ${TSUGUARD_SHELL-} == off ]] && return 0
    local entry num
    entry=$(HISTTIMEFORMAT= builtin history 1) || return 0
    [[ $entry =~ ^[[:space:]]*([0-9]+)[*]?[[:space:]][[:space:]](.*)$ ]] || return 0
    num=${BASH_REMATCH[1]}
    # Dòng không vào lịch sử (ignorespace/ignoredups) ⇒ `history 1` vẫn là mục đã xét: bỏ qua.
    [[ $num == "$__tsuguard_last" ]] && return 0
    __tsuguard_last=$num
    printf '%s' "${BASH_REMATCH[2]}" | "$__tsuguard_bin" hook shell --shell bash
    if (( $? == 1 )); then
        builtin history -d "$num" 2>/dev/null && __tsuguard_last=$((num - 1))
    fi
    return 0
}
# Lắp bẫy DEBUG ở dấu nhắc đầu tiên, không lúc nạp tệp: trong `source` và trong thân hàm, bash giấu bẫy DEBUG đang có
# (không functrace) nên `trap -p DEBUG` trả rỗng. Bẫy hiện có được đọc ở cấp cao nhất (đối số của PROMPT_COMMAND, chỉ
# một lần nhờ `${:-}` lười) rồi nối: bẫy sẵn có của người dùng chạy trước, tới Tsu Guard.
__tsuguard_arm() {
    __tsuguard_armed=1
    [[ -n ${__tsuguard_trap_set-} ]] && return 0
    __tsuguard_trap_set=1
    local prev=${1-}
    if [[ -n $prev ]]; then
        prev=${prev#trap -- }
        eval "prev=${prev% DEBUG}"
        [[ $prev == *__tsuguard_preexec* ]] || trap -- "$prev"$'\n''__tsuguard_preexec' DEBUG
    else
        trap -- '__tsuguard_preexec' DEBUG
    fi
}
__tsuguard_pc='__tsuguard_arm "${__tsuguard_trap_set:-$(trap -p DEBUG)}"'

if [[ -n ${__bp_imported-}${bash_preexec_imported-} ]]; then
    # bash-preexec đã nắm bẫy DEBUG: đi qua preexec_functions.
    __tsuguard_bp() { __tsuguard_armed=1; __tsuguard_preexec; }
    preexec_functions+=(__tsuguard_bp)
elif [[ $(declare -p PROMPT_COMMAND 2>/dev/null) == "declare -a"* ]]; then
    PROMPT_COMMAND+=("$__tsuguard_pc")
else
    PROMPT_COMMAND="${PROMPT_COMMAND:+$PROMPT_COMMAND$'\n'}$__tsuguard_pc"
fi
unset __tsuguard_pc
#@PUBLISH@

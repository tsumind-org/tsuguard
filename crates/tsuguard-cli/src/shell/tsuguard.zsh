# Tsu Guard - tích hợp zsh (S3 dòng lệnh, S5 phát hành). Sinh bởi `tsuguard shell init zsh`.
# Gỡ: `tsuguard uninstall --shell zsh`. Tắt tạm trong phiên: `export TSUGUARD_SHELL=off`.
# Dòng lệnh chứa secret ⇒ cảnh báo + không ghi vào lịch sử (zshaddhistory trả 1). Dòng lệnh chỉ đi qua stdin tới
# tsuguard cục bộ, không lưu, không gửi đi đâu (PRIVACY.md).
[[ -o interactive ]] || return 0
(( ${+__TSUGUARD_SHELL_LOADED} )) && return 0
typeset -g __TSUGUARD_SHELL_LOADED=1
typeset -g __tsuguard_bin=@TSUGUARD@

__tsuguard_addhistory() {
    emulate -L zsh
    [[ ${TSUGUARD_SHELL-} == off ]] && return 0
    local line=${1%$'\n'}
    [[ -n ${line//[[:space:]]/} ]] || return 0
    print -rn -- "$line" | "$__tsuguard_bin" hook shell --shell zsh
    (( $? == 1 )) && return 1
    return 0
}
autoload -Uz add-zsh-hook
add-zsh-hook zshaddhistory __tsuguard_addhistory
#@PUBLISH@

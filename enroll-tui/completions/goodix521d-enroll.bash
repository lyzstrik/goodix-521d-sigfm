_goodix521d_enroll() {
    local cur prev opts fingers
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    opts="--finger --user --replace --delete-all --verify --help --version"
    fingers="left-little-finger left-ring-finger left-middle-finger left-index-finger left-thumb right-thumb right-index-finger right-middle-finger right-ring-finger right-little-finger any"

    case "${prev}" in
        --finger)
            COMPREPLY=( $(compgen -W "${fingers}" -- "${cur}") )
            return 0
            ;;
        --user)
            COMPREPLY=( $(compgen -u -- "${cur}") )
            return 0
            ;;
    esac

    if [[ "${cur}" == --finger=* ]]; then
        local val="${cur#--finger=}"
        COMPREPLY=( $(compgen -P "--finger=" -W "${fingers}" -- "${val}") )
        return 0
    elif [[ "${cur}" == --user=* ]]; then
        local val="${cur#--user=}"
        COMPREPLY=( $(compgen -P "--user=" -u -- "${val}") )
        return 0
    fi

    COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
}
complete -F _goodix521d_enroll goodix521d-enroll

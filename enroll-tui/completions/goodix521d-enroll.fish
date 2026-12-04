set -l __goodix_fingers left-little-finger left-ring-finger left-middle-finger left-index-finger left-thumb right-thumb right-index-finger right-middle-finger right-ring-finger right-little-finger any

complete -c goodix521d-enroll -f
complete -c goodix521d-enroll -l finger -r -a "$__goodix_fingers" -d 'Finger to enroll or verify'
complete -c goodix521d-enroll -l user -r -a "(__fish_complete_users)" -d 'Target username'
complete -c goodix521d-enroll -l replace -d 'Delete existing print for the selected finger first'
complete -c goodix521d-enroll -l delete-all -d 'Delete all prints for the user before enrolling'
complete -c goodix521d-enroll -l verify -d 'Verify an enrolled fingerprint'
complete -c goodix521d-enroll -s h -l help -d 'Show help'
complete -c goodix521d-enroll -s V -l version -d 'Show version'

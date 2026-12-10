# fish completion for onrecord
complete -c onrecord -n '__fish_use_subcommand' -a 'add' -d 'append a claim'
complete -c onrecord -n '__fish_use_subcommand' -a 'get' -d 'retrieve a claim by id'
complete -c onrecord -n '__fish_use_subcommand' -a 'subject' -d 'retrieve a subject'
complete -c onrecord -n '__fish_use_subcommand' -a 'due' -d 'list the live claims due by a date'
complete -c onrecord -n '__fish_use_subcommand' -a 'check' -d 'name every defect'
complete -c onrecord -n '__fish_use_subcommand' -a 'completions' -d 'print shell completion script'
complete -c onrecord -n '__fish_use_subcommand' -a 'mcp' -d 'run local stdio MCP server'
complete -c onrecord -n '__fish_use_subcommand' -a 'mcp-config' -d 'print client MCP config snippet'
complete -c onrecord -s h -l help -d 'Show help'
complete -c onrecord -n '__fish_use_subcommand' -s V -l version -d 'Show version'
complete -c onrecord -n '__fish_seen_subcommand_from add' -l 'text' -r
complete -c onrecord -n '__fish_seen_subcommand_from add' -l 'asserter' -r
complete -c onrecord -n '__fish_seen_subcommand_from add' -l 'at' -r
complete -c onrecord -n '__fish_seen_subcommand_from add' -l 'evidence' -r
complete -c onrecord -n '__fish_seen_subcommand_from add' -l 'supersedes' -r
complete -c onrecord -n '__fish_seen_subcommand_from add' -l 'subject' -r
complete -c onrecord -n '__fish_seen_subcommand_from add' -l 'due' -r
complete -c onrecord -n '__fish_seen_subcommand_from subject due' -l 'fail-on-conflict' -d 'Exit 1 when unresolved conflicts exist'
complete -c onrecord -n '__fish_seen_subcommand_from completions' -a 'bash zsh fish powershell'
complete -c onrecord -n '__fish_seen_subcommand_from mcp-config' -a 'claude-code codex cursor gemini'

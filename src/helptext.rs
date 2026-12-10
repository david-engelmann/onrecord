//! Help and usage texts, generated from the
//! Python's own argparse rendering at 80 columns
//! (the oracle's -h output), pinned as constants,
//! extended for launch subcommands and flags.

pub const TOP_HELP: &str = "usage: onrecord [-h] [-V] {add,get,subject,due,check,completions,mcp,mcp-config} ...\n\npositional arguments:\n  {add,get,subject,due,check,completions,mcp,mcp-config}\n    add                 append a claim\n    get                 retrieve a claim by id\n    subject             retrieve a subject\n    due                 list the live claims due by a date\n    check               name every defect\n    completions         print shell completion script\n    mcp                 run local stdio MCP server\n    mcp-config          print MCP client configuration snippet\n\noptions:\n  -h, --help            show this help message and exit\n  -V, --version         show program's version number and exit\n";

pub const TOP_USAGE: &str =
    "usage: onrecord [-h] [-V] {add,get,subject,due,check,completions,mcp,mcp-config} ...\n";

pub const ADD_HELP: &str = "usage: onrecord add [-h] --text TEXT --asserter ASSERTER --at AT\n                    [--evidence EVIDENCE] [--supersedes SUPERSEDES]\n                    [--subject SUBJECT] [--due DUE]\n                    record\n\npositional arguments:\n  record                path to the JSONL claim record\n\noptions:\n  -h, --help            show this help message and exit\n  --text TEXT           claim assertion text\n  --asserter ASSERTER   agent, tool, or human asserter identity\n  --at AT               caller-supplied ISO 8601 observation timestamp\n  --evidence EVIDENCE   repeatable receipt in source:reference form\n  --supersedes SUPERSEDES\n                        existing live claim id replaced by this claim\n  --subject SUBJECT     optional subject key for lookup and conflict checks\n  --due DUE             optional calendar due date (YYYY-MM-DD)\n";

pub const ADD_USAGE: &str = "usage: onrecord add [-h] --text TEXT --asserter ASSERTER --at AT\n                    [--evidence EVIDENCE] [--supersedes SUPERSEDES]\n                    [--subject SUBJECT] [--due DUE]\n                    record\n";

pub const GET_HELP: &str = "usage: onrecord get [-h] record id\n\npositional arguments:\n  record\n  id\n\noptions:\n  -h, --help  show this help message and exit\n";

pub const GET_USAGE: &str = "usage: onrecord get [-h] record id\n";

pub const SUBJECT_HELP: &str = "usage: onrecord subject [-h] [--fail-on-conflict] record key\n\npositional arguments:\n  record\n  key\n\noptions:\n  -h, --help          show this help message and exit\n  --fail-on-conflict  exit 1 when multiple live claims conflict on the subject\n";

pub const SUBJECT_USAGE: &str = "usage: onrecord subject [-h] [--fail-on-conflict] record key\n";

pub const DUE_HELP: &str = "usage: onrecord due [-h] [--fail-on-conflict] record date\n\npositional arguments:\n  record\n  date\n\noptions:\n  -h, --help          show this help message and exit\n  --fail-on-conflict  exit 1 when due claims conflict on any subject\n";

pub const DUE_USAGE: &str = "usage: onrecord due [-h] [--fail-on-conflict] record date\n";

pub const CHECK_HELP: &str = "usage: onrecord check [-h] record\n\npositional arguments:\n  record\n\noptions:\n  -h, --help  show this help message and exit\n";

pub const CHECK_USAGE: &str = "usage: onrecord check [-h] record\n";

pub const COMPLETIONS_HELP: &str = "usage: onrecord completions [-h] {bash,zsh,fish,powershell}\n\npositional arguments:\n  {bash,zsh,fish,powershell}\n                        shell name\n\noptions:\n  -h, --help            show this help message and exit\n";

pub const COMPLETIONS_USAGE: &str = "usage: onrecord completions [-h] {bash,zsh,fish,powershell}\n";

pub const MCP_HELP: &str =
    "usage: onrecord mcp [-h]\n\noptions:\n  -h, --help  show this help message and exit\n";

pub const MCP_USAGE: &str = "usage: onrecord mcp [-h]\n";

pub const MCP_CONFIG_HELP: &str = "usage: onrecord mcp-config [-h] {claude-code,codex,cursor,gemini}\n\npositional arguments:\n  {claude-code,codex,cursor,gemini}\n                        target AI client\n\noptions:\n  -h, --help            show this help message and exit\n";

pub const MCP_CONFIG_USAGE: &str =
    "usage: onrecord mcp-config [-h] {claude-code,codex,cursor,gemini}\n";

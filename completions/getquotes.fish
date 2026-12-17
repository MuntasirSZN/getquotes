complete -c getquotes -s a -l authors -d 'Specify a list of authors to fetch quotes from' -r
complete -c getquotes -s t -l theme-color -d 'Set the theme color for the displayed quotes' -r
complete -c getquotes -l quote-style -d 'Set quote text styling, comma-separated (e.g. \'bold,#ff0000\', \'bg:blue\', \'linear-gradient(red, blue)\')' -r
complete -c getquotes -l author-style -d 'Set author line styling, comma-separated (e.g. \'italic,green\', \'bg:ansi256(17)\')' -r
complete -c getquotes -l nested-quote-style -d 'Set styling for quotes nested inside the quote text (e.g. \'underline,yellow\')' -r
complete -c getquotes -l box-style -d 'Set box border styling for box layout, comma-separated (e.g. \'#ff0000\', \'bg:linear-gradient(#000, #fff)\')' -r
complete -c getquotes -s m -l max-tries -d 'Set the maximum number of tries to fetch a quote' -r
complete -c getquotes -s l -l log-file -d 'Specify the log file path' -r
complete -c getquotes -s r -l rainbow-mode -d 'Enable rainbow mode for gradient rainbow quote colors' -r -f -a "true\t''
false\t''"
complete -c getquotes -s i -l init-cache -d 'Initialize quote cache (optionally specify comma-separated authors)' -r
complete -c getquotes -s C -l config -d 'Use a custom TOML configuration file' -r
complete -c getquotes -s c -l completion -d 'Generate shell completion script' -r -f -a "bash\t''
elvish\t''
fish\t''
powershell\t''
zsh\t''
nushell\t''"
complete -c getquotes -s o -l offline -d 'Run in offline mode, using cached quotes'
complete -c getquotes -s v -l version -d 'Print version information'
complete -c getquotes -s h -l help -d 'Print help'

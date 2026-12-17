
use builtin;
use str;

set edit:completion:arg-completer[getquotes] = {|@words|
    fn spaces {|n|
        builtin:repeat $n ' ' | str:join ''
    }
    fn cand {|text desc|
        edit:complex-candidate $text &display=$text' '(spaces (- 14 (wcswidth $text)))$desc
    }
    var command = 'getquotes'
    for word $words[1..-1] {
        if (str:has-prefix $word '-') {
            break
        }
        set command = $command';'$word
    }
    var completions = [
        &'getquotes'= {
            cand -a 'Specify a list of authors to fetch quotes from'
            cand --authors 'Specify a list of authors to fetch quotes from'
            cand -t 'Set the theme color for the displayed quotes'
            cand --theme-color 'Set the theme color for the displayed quotes'
            cand --quote-style 'Set quote text styling, comma-separated (e.g. ''bold,#ff0000'', ''bg:blue'', ''linear-gradient(red, blue)'')'
            cand --author-style 'Set author line styling, comma-separated (e.g. ''italic,green'', ''bg:ansi256(17)'')'
            cand --nested-quote-style 'Set styling for quotes nested inside the quote text (e.g. ''underline,yellow'')'
            cand --box-style 'Set box border styling for box layout, comma-separated (e.g. ''#ff0000'', ''bg:linear-gradient(#000, #fff)'')'
            cand -m 'Set the maximum number of tries to fetch a quote'
            cand --max-tries 'Set the maximum number of tries to fetch a quote'
            cand -l 'Specify the log file path'
            cand --log-file 'Specify the log file path'
            cand -r 'Enable rainbow mode for gradient rainbow quote colors'
            cand --rainbow-mode 'Enable rainbow mode for gradient rainbow quote colors'
            cand -i 'Initialize quote cache (optionally specify comma-separated authors)'
            cand --init-cache 'Initialize quote cache (optionally specify comma-separated authors)'
            cand -C 'Use a custom TOML configuration file'
            cand --config 'Use a custom TOML configuration file'
            cand -c 'Generate shell completion script'
            cand --completion 'Generate shell completion script'
            cand -o 'Run in offline mode, using cached quotes'
            cand --offline 'Run in offline mode, using cached quotes'
            cand -v 'Print version information'
            cand --version 'Print version information'
            cand -h 'Print help'
            cand --help 'Print help'
        }
    ]
    $completions[$command]
}

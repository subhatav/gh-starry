# Record demo with vhs
Output assets/demo.gif
Require cargo

# Set terminal to demo
Set Shell "zsh"
Set FontSize 14
Set Width 1200
Set Height 720
Set Padding 16
Set Theme "Catppuccin Mocha"
Set TypingSpeed 65ms

# Launch via cargo run
Type "cargo run"
Enter
Hide
Sleep 60s
Show

# Pick first star list
Sleep 800ms
Down
Down
Sleep 700ms

# Filter repos by name
Tab
Sleep 500ms
Type "/"
Sleep 250ms
Type "rust"
Sleep 900ms
Escape
Sleep 400ms

# Inspect repo details
Enter
Sleep 1.4s
Escape
Sleep 400ms

# Sort via sort picker
Type "s"
Sleep 700ms
Down
Sleep 500ms
Enter
Sleep 900ms

# Reverse & reset sort
Type "v"
Sleep 900ms
Type "z"
Sleep 800ms

# Preview manage lists
Space
Sleep 400ms
Down
Sleep 300ms
Space
Sleep 400ms
Type "m"
Sleep 1.2s
Escape
Sleep 400ms
Escape
Sleep 400ms

# Preview theme picker
Type "t"
Sleep 600ms
Down
Sleep 600ms
Down
Sleep 600ms
Escape
Sleep 400ms

# Open the help dialog
Type "?"
Sleep 1.4s
Escape
Sleep 400ms

# Quit app back to zsh
Type "q"
Sleep 400ms

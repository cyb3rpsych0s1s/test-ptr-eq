set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# default to steam default game dir
DEFAULT_GAME_DIR := join("C:\\", "Program Files (x86)", "Steam", "steamapps", "common", "Cyberpunk 2077")
game_dir            := env("GAME_DIR", DEFAULT_GAME_DIR)

plugin := 'ptreq'

install:
    cargo build --release; \
    Copy-Item -Force '{{ join("target", "release", plugin + ".dll") }}' '{{ join("packed", "red4ext", "plugins", plugin, plugin + ".dll") }}'
    Copy-Item -Force -Recurse '{{ join("packed", "*") }}' '{{game_dir}}'

uninstall:
    if (Test-Path '{{ join(game_dir, "red4ext", "plugins", plugin) }}') { [void](Remove-Item -Force -Recurse '{{ join(game_dir, "red4ext", "plugins", plugin) }}'); } \
    if (Test-Path '{{ join(game_dir, "r6", "scripts", "PtrEq") }}')     { [void](Remove-Item -Force -Recurse '{{ join(game_dir, "r6", "scripts", "PtrEq") }}');     }
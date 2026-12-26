$target = "/tmp/codecrafters-build-shell-rust"

Push-Location F:\code-crafters\codecrafters-shell-rust
try {
    cargo build --release --target-dir=$target --manifest-path Cargo.toml
    if ($LASTEXITCODE -ne 0) { return }   # don't run a stale binary

    Set-Location "$target/release"
    ./codecrafters-shell.exe
}
finally {
    Pop-Location
}

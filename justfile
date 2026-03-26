set windows-shell := ['cmd', '/c']

build:
    cargo build

install: install-sh install-cygpath

install-sh:
    cargo install --path ./sh

install-cygpath:
    cargo install --path ./cygpath

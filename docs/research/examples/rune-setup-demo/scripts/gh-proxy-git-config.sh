#!/bin/sh
# Route GitHub fetches through gh-proxy. Required alongside `[net] git-fetch-with-cli = true`
# in .cargo/config.toml (Cargo passes the original URL to `git`, which rewrites it).
# gh-proxy occasionally returns 429 on git; retry, or drop this to fetch direct from github.com.
git config --global url."https://gh-proxy.com/https://github.com/".insteadOf "https://github.com/"

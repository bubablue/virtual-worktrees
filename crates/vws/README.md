# vws

Instant copy-on-write Git workspaces.

Give every branch, agent and review its own full working tree, with dependencies already installed, in about a second and with almost no extra disk.

- **Real worktrees:** every workspace is a standard linked Git worktree that editors and the `git` CLI see as normal.
- **Nothing copied:** files and whatever setup installed are copy-on-write clones of a clean template. They share disk blocks until someone edits them.
- **Any stack:** vws knows no language or package manager. The repository's `.vws.toml` says what setup runs and when its output can be reused.
- **Crash-safe:** create, remove and template builds are journaled, and an interrupted one is undone or finished the next time vws runs.
- **Built for agents:** a daemon with a JSON socket and an MCP server (`vws mcp`) let tools and AI agents create, fork and remove workspaces themselves.
- **Never a silent copy:** a clone either succeeds or fails with an explicit error.

## Install

```sh
cargo install --locked vws
```

Requires macOS with APFS, or Linux with btrfs or reflink-enabled XFS. Run `vws doctor` to check your Git version and filesystem.

## Quick start

```sh
vws create ~/Projects/my-app feature/auth
vws open feature/auth --app code
vws remove feature/auth --delete-branch
```

Every command takes `--json` for machine-readable output.

Commands, the setup config, benchmarks and how it works: [github.com/bubablue/virtual-worktrees](https://github.com/bubablue/virtual-worktrees).

## License

MIT

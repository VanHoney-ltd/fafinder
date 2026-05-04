# fafinder

A fast file finder that doesn't make you memorize flags. Powered by the NEMESIS ENGINE.

## the problem

`find` syntax is hostile. `fafind` defaults to `/` and uses "stem matching" that surprises you every time. You just want to *look* for a file, not write a dissertation.

## the solution: verbs

Install once. You get six commands. Each one does what it sounds like.

| command | what it does | flags? |
|---------|-------------|--------|
| `scan foo` | quick scan of current directory | nope |
| `look foo` | look around your home directory | nope |
| `hunt foo` | hunt the entire filesystem | nope |
| `dig foo` | dig deep locally (hidden files, no gitignore) | nope |
| `seek foo` | seek thoroughly in your home | nope |
| `peek foo` | peek interactively and pick a result | nope |

The verb **is** the flag. Your muscle memory becomes English.

## examples

```bash
scan midterm           # find midterm in PWD
look resume.pdf        # find resume.pdf in ~
hunt nginx.conf        # find nginx.conf anywhere (needs root for some dirs)
dig .env               # dig up hidden .env files locally
peek main              # fuzzy-find 'main', hit enter to print path
peek main --open       # same, but open containing folder when picked
peek main --terminal   # same, but spawn a terminal in that directory
```

## expert mode

`fafinder` itself accepts normal flags for scripts and aliases:

```bash
fafinder -H -I pattern dir    # include hidden, ignore no gitignores
fafinder --pick pattern .     # force interactive picker
fafinder --files pattern .    # files only
fafinder --dirs pattern .     # directories only
```

## install

### from source

```bash
cargo build --release
sudo make install
```

This installs `fafinder` and symlinks `scan`, `look`, `hunt`, `dig`, `seek`, `peek`.

### AUR

```bash
yay -S fafinder
```

## config

`~/.config/fafinder/config.toml`:

```toml
hidden = false
no_ignore = false
case_sensitive = false
precise = false
substr = true
files = false
dirs = false
quiet = false
exclude = ["node_modules", "target", ".cache"]
```

## what makes it fast

- parallel traversal via `ignore`
- SIMD substring search via `memchr`
- no unnecessary allocations in the hot loop
- lock-free counters

## what makes it friendly

- defaults to `.`, not `/`
- respects `.gitignore` by default
- case-insensitive substring matching by default
- interactive picker with fuzzy finding
- open results in your file manager or terminal

## license

MIT. Do what you want.

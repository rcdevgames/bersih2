# bersih2

Tool CLI Rust buat bersihin cache, log, dan sampah di VPS. Scan dulu, lapor total ukuran, baru tanya konfirmasi (default N).

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/rcdevgames/bersih2/main/install.sh | sh
```

Script-nya ngambil binary dari GitHub Release terbaru, verifikasi SHA256, lalu pasang ke `/usr/local/bin/bersih2`. Butuh `sudo` kalau user saat ini nggak punya akses tulis ke `/usr/local/bin`.

Bisa juga build dari source:

```sh
git clone git@github.com:rcdevgames/bersih2.git
cd bersih2
cargo build --release
sudo install -m 755 target/release/bersih2 /usr/local/bin/bersih2
```

## Pakai

```sh
sudo bersih2              # default: cache saja
sudo bersih2 --logs       # + log rotate & ~/.cache lama
sudo bersih2 --tmp        # + /tmp & /var/tmp lama
sudo bersih2 --junk       # + backup lama & core dump
sudo bersih2 --all        # semuanya
sudo bersih2 --days 30    # ubah ambang umur (default 7 hari)
sudo bersih2 --apply      # skip prompt y/N
```

Tiap kali jalan: scan → daftar kandidat + total ukuran → prompt `Hapus semua? [y/N]` (Enter = batal). `--apply` langsung hapus tanpa nanya.

## Yang dibersihin

**Default (cache):**
- `/var/cache/apt/archives/*.deb` dan `*.partial`
- Cache toolchain per user (`/root` + semua home): npm `_cacache`, pnpm store + `.cache/pnpm`, bun install cache, composer cache, cargo registry/git, `go/pkg/mod`

**`--logs`:**
- `/var/log`: file rotated (`.gz`, `.old`, `.1`–`.5`, `.xz`, `.zst`) dan entri lebih tua dari `--days`
- `~/.cache` entry lama

**`--tmp`:** entri di `/tmp` dan `/var/tmp` lebih tua dari `--days`

**`--junk`:** `/var/backups/*.old`, `/var/lib/systemd/coredump/*`

## Yang nggak pernah disentuh

`/proc`, `/sys`, `/dev`, `/run`, `/boot`, `/etc/caddy`, `/home/ubuntu/.hermes`, `/swap.img`. Rust toolchain (`~/.rustup/toolchains`) juga sengaja nggak masuk target — hapus itu = toolchain hilang.

## Catatan

Hapus cache = download ulang saat install berikutnya (lebih lama, bukan rusak). File `~/.cache/pnpm` termasuk target default. Rotasi log yang masih dipakai service bisa muncul sebagai kandidat — selalu baca hasil scan sebelum jawab `y`.

## License

MIT

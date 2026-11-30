// bersih2: hapus cache/log/sampah di VPS. Scan dulu, tanya Y/N (default N) sebelum hapus.
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const PROTECTED: &[&str] = &[
    "/proc", "/sys", "/dev", "/run", "/boot", "/etc/caddy",
    "/home/ubuntu/.hermes", // agent state — jangan disentuh
    "/swap.img",
];

fn human(bytes: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut b = bytes as f64;
    let mut i = 0;
    while b >= 1024.0 && i < 4 { b /= 1024.0; i += 1; }
    format!("{:.1}{}", b, U[i])
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for e in entries.flatten() {
            let p = e.path();
            if let Ok(meta) = e.metadata() {
                total += if meta.is_dir() { dir_size(&p) } else { meta.len() };
            }
        }
    } else if let Ok(meta) = fs::symlink_metadata(path) {
        total += meta.len();
    }
    total
}

fn is_protected(path: &Path) -> bool {
    PROTECTED.iter().any(|p| path.starts_with(p))
}

fn older_than(path: &Path, days: u64) -> bool {
    let cutoff = SystemTime::now() - Duration::from_secs(days * 86400);
    fs::metadata(path).and_then(|m| m.modified()).map(|t| t < cutoff).unwrap_or(false)
}

fn name_matches(file: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|pat| file.ends_with(pat))
}

struct Report { freed: u64, count: usize }

// Hapus entri direct di root yang match pattern nama ATAU lebih tua dari age_days.
// age_days=0 berarti tidak pakai umur, cuma nama.
fn clean_files(root: &Path, patterns: &[&str], age_days: u64, apply: bool, rep: &mut Report) {
    let entries = match fs::read_dir(root) { Ok(e) => e, Err(_) => return };
    for e in entries.flatten() {
        let p = e.path();
        if is_protected(&p) { continue; }
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let hit = (!patterns.is_empty() && name_matches(fname, patterns))
            || (age_days > 0 && older_than(&p, age_days));
        if !hit { continue; }
        let size = dir_size(&p);
        println!("  {} {}", if apply { "hapus" } else { "akan hapus" }, p.display());
        rep.freed += size;
        rep.count += 1;
        if apply {
            let _ = if p.is_dir() && !p.is_symlink() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let help = args.iter().any(|a| a == "--help" || a == "-h");
    if help {
        println!("bersih2 — bersihin cache/log/sampah VPS");
        println!("  (default)        cache saja: apt archives + npm/pnpm/bun/go/composer/cargo");
        println!("  --logs           log rotate + ~/.cache lama");
        println!("  --tmp            /tmp & /var/tmp lama");
        println!("  --junk           backup lama + core dump");
        println!("  --all            semuanya");
        println!("  --days N         ambang umur hari (default 7)");
        println!("  --apply          skip prompt y/N");
        return;
    }
    let apply_flag = args.iter().any(|a| a == "--apply");
    let all = args.iter().any(|a| a == "--all");
    let logs = all || args.iter().any(|a| a == "--logs");
    let tmp = all || args.iter().any(|a| a == "--tmp");
    let junk = all || args.iter().any(|a| a == "--junk");
    let days: u64 = args.iter().position(|a| a == "--days")
        .and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(7);

    // Default (tanpa flag) = cache saja. Log/tmp/sampah butuh parameter eksplisit.
    println!("bersih2 [scan] mode={} — umur >{} hari",
        if all { "all" } else if logs || tmp || junk { "custom" } else { "cache" }, days);
    let mut rep = Report { freed: 0, count: 0 };
    scan(&mut rep, days, false, logs, tmp, junk);
    println!("\nTotal kandidat: {} entri, ~{}", rep.count, human(rep.freed));

    if rep.count == 0 { println!("Nggak ada yang perlu dibersihkan."); return; }

    let will_apply = if apply_flag { true } else {
        print!("Hapus semua? [y/N]: ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap_or(0);
        matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
    };
    if !will_apply { println!("Batal — nggak ada yang dihapus."); return; }

    let mut rep2 = Report { freed: 0, count: 0 };
    scan(&mut rep2, days, true, logs, tmp, junk);
    println!("\nSelesai. Freed ~{}", human(rep2.freed));
}

fn scan(rep: &mut Report, days: u64, apply: bool, logs: bool, tmp: bool, junk: bool) {
    // 1. apt archives (.deb basi) — selalu (cache)
    println!("\n== /var/cache/apt/archives ==");
    clean_files(Path::new("/var/cache/apt/archives"), &[".deb", ".partial"], 0, apply, rep);

    // 2. log lama/rotated — butuh --logs / --all
    if logs {
        println!("\n== /var/log (rotated + >{} hari) ==", days);
        clean_files(Path::new("/var/log"), &[".gz", ".old", ".1", ".2", ".3", ".4", ".5", ".xz", ".zst"], days, apply, rep);
    }

    // 3. user caches lama — butuh --logs / --all (masuk kategori non-cache umum)
    if logs {
        for home in ["/home/ubuntu", "/root"] {
            let c = PathBuf::from(home).join(".cache");
            if c.exists() {
                println!("\n== {} (>{} hari) ==", c.display(), days);
                clean_files(&c, &[], days, apply, rep);
            }
        }
    }

    // 4. tmp — butuh --tmp / --all
    if tmp {
        for t in ["/tmp", "/var/tmp"] {
            println!("\n== {} (>{} hari) ==", t, days);
            clean_files(Path::new(t), &[], days, apply, rep);
        }
    }

    // 5. cache toolchain dev (npm, pnpm, bun, go, composer, cargo registry)
    println!("\n== cache bahasa/toolchain ==");
    let mut homes = vec![PathBuf::from("/root")];
    if let Ok(entries) = fs::read_dir("/home") {
        for e in entries.flatten() { homes.push(e.path()); }
    }
    let subdirs = [".npm/_cacache", ".local/share/pnpm", ".pnpm-store", ".bun/install/cache",
                   ".cache/pnpm", ".composer/cache", ".cargo/registry", ".cargo/git", "go/pkg/mod"];
    for h in &homes {
        for sub in subdirs {
            let p = h.join(sub);
            if p.exists() && !is_protected(&p) {
                let size = dir_size(&p);
                println!("  {} {} ({})", if apply { "hapus" } else { "akan hapus" }, p.display(), human(size));
                rep.freed += size; rep.count += 1;
                if apply { let _ = fs::remove_dir_all(&p); }
            }
        }
    }

    // 6. sampah umum lain — butuh --junk / --all
    if junk {
        println!("\n== sampah umum ==");
        for pat in ["/var/backups/*.old", "/var/lib/systemd/coredump/*"] {
            for p in glob_simple(pat) {
                if is_protected(&p) { continue; }
                let size = dir_size(&p);
                println!("  {} {}", if apply { "hapus" } else { "akan hapus" }, p.display());
                rep.freed += size; rep.count += 1;
                if apply { let _ = fs::remove_file(&p); }
            }
        }
    }
}

// glob mini cuma buat prefix/*.ext tanpa dependency crate
fn glob_simple(pattern: &str) -> Vec<PathBuf> {
    let p = Path::new(pattern);
    let parent = match p.parent() { Some(d) => d, None => return vec![] };
    let suffix = match p.file_name().and_then(|s| s.to_str()) {
        Some(s) if s.starts_with('*') => &s[1..],
        _ => return vec![],
    };
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(parent) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if suffix.is_empty() || name.ends_with(suffix) { out.push(e.path()); }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn human_units() {
        assert_eq!(human(0), "0.0B");
        assert_eq!(human(1024), "1.0KB");
        assert_eq!(human(1536), "1.5KB");
    }
    #[test]
    fn protected_blocks_hermes() {
        assert!(is_protected(Path::new("/home/ubuntu/.hermes/x")));
        assert!(!is_protected(Path::new("/home/ubuntu/.cache/x")));
    }
    #[test]
    fn name_match_rotated_logs() {
        assert!(name_matches("auth.log.1", &[".1"]));
        assert!(name_matches("x.gz", &[".gz"]));
        assert!(!name_matches("x.txt", &[".gz"]));
    }
}

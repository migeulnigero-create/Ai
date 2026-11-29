mod engine;

use engine::{obfuscate_luau, ObfOptions};
use std::env;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Kullanım: {} <giris.luau> <cikis.luau>", args[0]);
        std::process::exit(1);
    }

    let src = fs::read_to_string(&args[1]).expect("Giriş dosyası okunamadı");
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xCAFEBABE);

    let opts = ObfOptions {
        seed,
        encrypt_constants: true,
        opaque_predicates: true,
        anti_tamper: true,
    };

    match obfuscate_luau(&src, opts) {
        Ok((out, stats)) => {
            fs::write(&args[2], &out).expect("Çıkış dosyası yazılamadı");
            println!(
                "Obfuscation tamamlandı! Opcode: {}, Sabit: {}, Proto: {}, Boyut: {} byte",
                stats.opcode_count, stats.const_count, stats.proto_count, stats.output_bytes
            );
        }
        Err(e) => {
            eprintln!("Derleme/Parse Hatası: {}", e);
            std::process::exit(1);
        }
    }
}

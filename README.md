# Saf Rust Mini-LLM (Her Gece Büyüyen Yapay Zeka)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış Türkçe Char-Level GRU dil modeli. İlk yüklemede **~100.000 parametre** (`H=144`) ile başlar ve GitHub Actions üzerinde otomatik derlenip çalışır; ardından her gece **+4 nöron** eklenerek parametre sayısı büyür, güncel durum ve GitHub Pages linki bu dosyaya otomatik yazılır.

## Mobil Kurulum (3 Adım)
1. Bu ZIP dosyasını telefonunda aç (`unzip`) ve içindeki tüm dosyaları (`.github/` klasörü dahil) yeni bir GitHub reposuna yükle.
2. GitHub reposunda **Settings → Pages → Build and deployment → Source** kısmından **GitHub Actions** seçeneğini seç.
3. İlk yükleme anında GitHub Actions otomatik tetiklenir; ~100.000 parametreli ilk modeli eğitir, WebAssembly'ye derler, bu `README.md` dosyasını canlı GitHub Pages linki ve anlık istatistiklerle günceller.

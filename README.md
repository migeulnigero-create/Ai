# Saf Rust Mini-LLM (Kendi Kendini Geliştiren Yapay Zeka)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış **~100.000 parametreli** Türkçe Char-Level GRU dil modeli. İlk GitHub Actions çalışmasından sonra bu dosya otomatik olarak canlı GitHub Pages linki, güncel Loss oranı ve örnek cevaplarla güncellenecektir.

## Mobil Kurulum (3 Adım)
1. Bu ZIP dosyasını telefonunda aç (`unzip`) ve içindeki tüm dosyaları (`.github/` klasörü dahil) yeni bir GitHub reposuna yükle.
2. GitHub reposunda **Settings → Pages → Build and deployment → Source** kısmından **GitHub Actions** seçeneğini seç.
3. Her gece **03:00 (TRT)**'te model otomatik olarak `model.bin` üzerinden eğitilmeye devam eder, `README.md` dosyasını anlık verilerle günceller ve GitHub Pages'e yayınlar.

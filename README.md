# Saf Rust Mini-LLM (Her Gece Büyüyen Yapay Zeka)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış Türkçe Char-Level GRU dil modeli. İlk yüklemede **~100.000 parametre** (`144 nöron`) ile başlar; her commit'te ve her gece **03:00 (TRT)**'te otomatik olarak eğitilip büyür, bu `README.md` dosyasını canlı verilerle yeniler.

## Canlı Sohbet (GitHub Pages)
- **Web Arayüzü:** İlk GitHub Actions çalışması tamamlandığında canlı `github.io` linkiniz otomatik olarak buraya eklenecektir.

## Anlık Model Durumu (Başlangıç)
| Özellik | Değer |
| :--- | :--- |
| **Durum** | İlk yükleme (Actions çalıştığında otomatik güncellenir) |
| **Toplam Parametre** | **~101.711** |
| **Gizli Katman (Nöron)** | **144 nöron** (Her eğitimde +4 nöron büyür) |
| **Alfabe Boyutu (V)** | ~95 karakter (Türkçe dahil) |
| **Veri Kaynağı** | `sohbet.txt` (40 örnek) |

## Örnek Çıktı
- **Sen:** `merhaba kanka nasılsın`  
  **Kanka:** `iyiyim kanka senden naber`

## Mobil Kurulum (3 Adım)
1. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın.
2. Veri setini büyütmek için mobilden `sohbet.txt` dosyasını düzenleyip commit atın (her commit'te model ve `README.md` yenilenir).
3. Her gece **03:00 (TRT)**'te GitHub Actions otomatik çalışır ve nöron/parametre sayısını artırır.

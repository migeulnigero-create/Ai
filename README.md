# Saf Rust Mini-LLM (2 Katmanlı Word-Level GRU)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış **milyon+ parametreli**, geniş kelime dağarcıklı Türkçe yapay zeka modeli. Her commit'te ve her gece **03:00 (TRT)**'te otomatik olarak eğitilir, her katmanına **+16 nöron** ekleyerek büyür ve canlı web arayüzünü yayınlar.

## Canlı Sohbet (GitHub Pages)
- **Web Arayüzü:** [https://migeulnigero-create.github.io/Ai/](https://migeulnigero-create.github.io/Ai/)

## Anlık Model Durumu
| Özellik | Değer |
| :--- | :--- |
| **Son Güncelleme** | `2026-11-29 23:23:49 TRT` |
| **Mimari** | 2 Katmanlı Word-Level GRU (Top-K + Repetition Penalty) |
| **Eğitim Modu** | Gece Büyümesi (+16 Nöron/Katman & Fine-Tune) |
| **Toplam Parametre** | **1287534** (Önceki: 1181998, Eklenen: +105536) |
| **Gizli Katman (H)** | 320 → **336** nöron (x2 katman) |
| **Kelime Dağarcığı (V)** | **302 kelime** |
| **Veri Kaynağı** | `sohbet.txt` (1526 örnek) |
| **Son Tur Adımı** | 1200 adım |
| **Son Ortalama Loss** | `0.4659` |

## Anlık Örnek Çıktılar
- **Sen:** `merhaba kanka nasılsın`  
  **Kanka:** `iyiyim kanka bugün enerji doluyum senin keyfin nasıl. bugün ilginç bir müzik üzerinde geliştiriyoruz.`
- **Sen:** `rust dili nasıl`  
  **Kanka:** `sence çok güvenli ve bellek dostu bir sistem programlama dili kanka. bugün sağlam bir tasarım üzerinde geliştiriyoruz.`

## Mobil Kullanım (3 Adım)
1. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın.
2. Veri setini büyütmek için `sohbet.txt` dosyasını güncelleyip commit atın (her commit'te model ve `README.md` yenilenir).
3. Her gece **03:00 (TRT)**'te GitHub Actions otomatik çalışır ve nöron/parametre sayısını artırır.

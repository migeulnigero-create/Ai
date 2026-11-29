# Saf Rust Mini-LLM (2 Katmanlı Word-Level GRU)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış **milyon+ parametreli**, geniş kelime dağarcıklı Türkçe yapay zeka modeli. Her commit'te ve her gece **03:00 (TRT)**'te otomatik olarak eğitilir, her katmanına **+16 nöron** ekleyerek büyür ve canlı web arayüzünü yayınlar.

## Canlı Sohbet (GitHub Pages)
- **Web Arayüzü:** [https://migeulnigero-create.github.io/Ai/](https://migeulnigero-create.github.io/Ai/)

## Anlık Model Durumu
| Özellik | Değer |
| :--- | :--- |
| **Son Güncelleme** | `2026-11-29 17:55:37 TRT` |
| **Mimari** | 2 Katmanlı Word-Level GRU (Top-K + Repetition Penalty) |
| **Eğitim Modu** | İlk Kurulum Eğitimi (2 Katmanlı GRU) |
| **Toplam Parametre** | **1181998** (Önceki: 1181998, Eklenen: +0) |
| **Gizli Katman (H)** | 320 → **320** nöron (x2 katman) |
| **Kelime Dağarcığı (V)** | **302 kelime** |
| **Veri Kaynağı** | `sohbet.txt` (1526 örnek) |
| **Son Tur Adımı** | 2000 adım |
| **Son Ortalama Loss** | `0.5144` |

## Anlık Örnek Çıktılar
- **Sen:** `merhaba kanka nasılsın`  
  **Kanka:** `iyiyim kanka bugün enerji doluyum senin keyfin nasıl. bugün akıcı bir çalışma üzerinde hazırlıyoruz.`
- **Sen:** `rust dili nasıl`  
  **Kanka:** `çok hızlı güvenli ve bellek dostu bir sistem programlama dili kanka. bugün akıcı bir çalışma üzerinde hazırlıyoruz.`

## Mobil Kullanım (3 Adım)
1. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın.
2. Veri setini büyütmek için `sohbet.txt` dosyasını güncelleyip commit atın (her commit'te model ve `README.md` yenilenir).
3. Her gece **03:00 (TRT)**'te GitHub Actions otomatik çalışır ve nöron/parametre sayısını artırır.

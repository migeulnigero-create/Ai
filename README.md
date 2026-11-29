# Saf Rust Mini-LLM (2 Katmanlı Word-Level GRU)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış **milyon+ parametreli**, geniş kelime dağarcıklı Türkçe yapay zeka modeli. İlk yüklemede otomatik olarak eğitilir, her commit'te ve her gece **03:00 (TRT)**'te her katmanına **+16 nöron** ekleyerek büyür.

## Canlı Sohbet (GitHub Pages)
- **Web Arayüzü:** İlk GitHub Actions çalışması tamamlandığında canlı `github.io` linkiniz otomatik olarak buraya eklenecektir.

## Anlık Model Durumu (Başlangıç)
| Özellik | Değer |
| :--- | :--- |
| **Mimari** | 2 Katmanlı Word-Level GRU (Top-K + Repetition Penalty) |
| **Toplam Parametre** | **2.000.000+** (Kelime dağarcığına göre otomatik ölçeklenir) |
| **Gizli Katman (H)** | **320 nöron x 2 katman** (Her gece +16 nöron büyür) |
| **Kelime Dağarcığı** | Maksimum 10.000 benzersiz Türkçe kelime |

## Mobil Kurulum (3 Adım)
1. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın.
2. `sohbet.txt` dosyasını düzenleyip commit attığınızda model ve `README.md` anında yenilenir.
3. Her gece **03:00 (TRT)**'te GitHub Actions otomatik çalışır.

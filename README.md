# Saf Rust Mini-LLM (Her Gece Büyüyen Yapay Zeka)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış Türkçe Char-Level GRU dil modeli. İlk kurulumda **~100.000 parametre** ile başlar; her commit'te ve her gece otomatik olarak uyanıp gizli katmanını **+4 nöron** büyütür, `model.bin` dosyasını yeniden eğitir, bu `README.md` dosyasını anlık verilerle günceller ve canlı sohbet arayüzünü yayınlar.

## Canlı Sohbet (GitHub Pages)
- **Web Arayüzü:** [https://migeulnigero-create.github.io/Ai/](https://migeulnigero-create.github.io/Ai/)

## Anlık Model Durumu
| Özellik | Değer |
| :--- | :--- |
| **Son Güncelleme** | `2026-11-29 17:50:56 TRT` |
| **Eğitim Modu** | İlk Kurulum Eğitimi (~100K) |
| **Toplam Parametre** | **100553** (Önceki: 100553, Eklenen: +0) |
| **Gizli Katman (Nöron)** | 144 → **144** nöron |
| **Alfabe Boyutu (V)** | 89 karakter (Türkçe dahil) |
| **Veri Kaynağı** | `sohbet.txt` (40 örnek) |
| **Son Tur Adımı** | 3000 adım |
| **Son Ortalama Loss** | `0.0793` |

## Anlık Örnek Çıktılar
- **Sen:** `merhaba kanka nasılsın`  
  **Kanka:** `iyiyim kanka senden naber`
- **Sen:** `rust dili nasıl`  
  **Kanka:** `çok hızlı ve güvenli kanka öğrenmeye değer`

## Mobil Kullanım (3 Adım)
1. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın (ilk yüklemede otomatik çalışır).
2. Veri setini büyütmek için mobilden `sohbet.txt` dosyasını düzenleyip commit atın (her commit'te model ve `README.md` yenilenir).
3. Her gece **03:00 (TRT)**'te GitHub Actions otomatik çalışır ve nöron/parametre sayısını artırır.

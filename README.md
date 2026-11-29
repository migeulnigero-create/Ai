# God-Level Luau VM Obfuscator (Saf Rust + WebAssembly)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan Saf Rust ile yazılmış **Register-Tabanlı Sanal Makine (VM) Obfuscator**.

## Özellikler
- **Tam Luau Lexer & Recursive-Descent Parser:** Değişkenler, döngüler (`for`, `while`, `repeat`), koşullar (`if/elseif/else`), tablolar, fonksiyonlar (`local function`), metot çağrıları (`obj:Method()`) ve birleşik atamalar (`+=`, `-=`, `..=`).
- **Özel Register-Tabanlı VM Bytecode Derleyicisi:** AST'yi 28 komutluk özel sanal makine bytecode'una derler.
- **Dinamik Opcode Karıştırma:** Her derlemede tüm opcode numaraları rastgele permüte edilir ve `PC` tabanlı XOR maskesiyle paketlenir.
- **Rolling-Key Sabit Şifreleme:** Tüm string sabitleri dinamik XOR anahtar akışıyla şifrelenir; çıktıda düz metin kalmaz.
- **Opaque Predicates & Polimorfik VM:** Rastgele değişken isimleri ve sahte dallanma koşullarıyla gömülü Luau VM yorumlayıcısı üretir.

## Mobil Kurulum (GitHub Pages)
1. ZIP'i açıp tüm dosyaları yeni bir GitHub reposuna yükleyin.
2. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın.
3. Yayınlanan `github.io` sayfasından telefonunuzla doğrudan Luau kodlarını obfuscate edin!

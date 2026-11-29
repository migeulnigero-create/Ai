# God-Level Luau VM Obfuscator v2 (Saf Rust + WebAssembly)

Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan Saf Rust ile yazılmış, **Upvalue (Closure)**, **Çoklu Dönüş (`a, b = f()`)**, **For-In Döngüleri**, **Hex Rolling-XOR Sabit Şifreleme**, **Junk Opcode** ve **Anti-Tamper** korumalı Register-Tabanlı VM Obfuscator.

## Doğrulama Testleri (CI)
GitHub Actions her push işleminde `test_suite.luau` dosyasını (değişkenler, döngüler, tablolar, `ipairs`, metot çağrıları, upvalue closure'lar, çoklu dönüşler, özyineleme) hem orijinal hem de obfuscate edilmiş haliyle çalıştırıp çıktıları `diff` ile karşılaştırarak **%100 uyumluluğu** otomatik doğrular.

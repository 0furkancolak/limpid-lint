<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="">

<h1>Limpid Lint</h1>

Okunması zor Rust kodunu bulur ve her yer için kısa bir öneri yazar. Clippy ile birlikte kullanılır, onun yaptığını tekrarlamaz.

[Web sitesi](https://limpid-lint.nafru.com/) | [İndirme](https://github.com/0furkancolak/limpid-lint/releases/latest) | [Destek](https://github.com/sponsors/nafrucom)

[English](README.md) | Türkçe | [Deutsch](README.de.md)

[![Sürüm](https://img.shields.io/github/v/release/0furkancolak/limpid-lint)](https://github.com/0furkancolak/limpid-lint/releases/latest)
[![CI](https://github.com/0furkancolak/limpid-lint/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/limpid-lint/actions/workflows/ci.yml)
[![Lisans](https://img.shields.io/badge/Lisans-Apache--2.0-blue)](LICENSE)

</div>

![Limpid Lint adsız bir demet alanını, çıplak bir true argümanını ve dokuz metotluk bir zinciri kod satırı ve öneriyle birlikte bildiriyor](docs/ekran.png)

## Neden

Kod derleniyor, Clippy de susuyor. Yine de `render(page, true, 3)` satırını okuyan biri fonksiyonu açmadan `true` değerinin ne olduğunu bilemiyor. `row.2` nedir, sekiz halkalı zincirin ortasında ne oluyor? Alışılmış araçlar bunlara bakmadığı için aynı yorumlar her kod incelemesinde yeniden yazılıyor.

Limpid Lint tam bu kalıpları arar ve yerine ne yazılabileceğini söyler. İncelemeyi yapan kişiye de mantığa bakacak zaman kalır.

## Özellikler

Aşağıdaki kurallar her zaman çalışır. Sayı sınırı aşınca bulgu yazılır, sınırları değiştirebilirsiniz:

| Kural | Neyi bulur | Sınır |
| --- | --- | --- |
| `positional-bool` | `render(page, true)` gibi çıplak `true` ve `false` argümanları | 0 |
| `magic-index` | `row.2`, `fields[4]` ve `&bytes[4..8]` gibi açıklamasız sayılar | 0 |
| `large-test-module` | Kodun arasında duran büyük `#[cfg(test)]` modülleri | 50 satır |
| `long-method-chain` | Uzun metot zincirleri | 6 çağrı |
| `long-closure-chain` | Closure alan çağrıların uzun zincirleri | 3 çağrı |
| `unused-allow` | Hiçbir şeyi susturmayan susturma yorumları | 0 |

- **İsteğe bağlı altı kural daha.** Uzun `match` kolları ve koşullar, olumsuz ve çok kısa adlar, dönüş türü olarak büyük demetler ve yorum satırına alınmış kod.
- **Yalnızca değiştirdikleriniz.** `--changed` git'e eklenmiş dosyalara, `--since origin/main` dalınızın dosyalarına bakar.
- **Eski projelerde sakin başlangıç.** Taban dosyası bugünkü bulguları gizler, yalnızca yeniler bildirilir.
- **Yola göre ayar.** `limpid-lint.toml` sınırları, `warn` veya `error` düzeyini, dışlanan dosyaları ve bazı klasörler için istisnaları belirler.
- **Her kural kendini açıklar.** `--explain` nedenini, bir örneği ve ayarlarını yazar.
- **CI için çıktı.** JSON, SARIF ve GitHub Actions açıklamaları.

## Kurulum

**macOS ve Linux**, [Homebrew](https://brew.sh) ile:

```sh
brew install 0furkancolak/tap/limpid-lint
```

**Windows**, [Scoop](https://scoop.sh) ile:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install limpid-lint
```

**Kurulum dosyaları ve arşivler** [son sürümün sayfasındadır](https://github.com/0furkancolak/limpid-lint/releases/latest):

| Sistem | Dosya |
| --- | --- |
| Windows (x86_64) | `-setup.exe`, yalnızca sizin kullanıcınız için kurar ve programı `PATH` değerine ekler, ya da `.zip` |
| Debian ve Ubuntu (x86_64) | `.deb` |
| Diğer Linux sistemleri (x86_64) | `.tar.gz` |
| macOS (Apple Silicon ve Intel) | `.zip` |

Mac paketi imzalı ve Apple onaylıdır. Windows dosyaları imzasızdır, elle indirdiğiniz dosyayı ilk açışınızda Windows uyarır. İndirdiğiniz dosyanın bozulmadığını aynı sayfadaki `SHA256SUMS` ile denetleyebilirsiniz. git seçenekleri için `git` gerekir.

**Kaynaktan** kurmak için kararlı bir Rust sürümü gerekir:

```sh
git clone https://github.com/0furkancolak/limpid-lint
cd limpid-lint
cargo install --locked --path .
```

## Hızlı başlangıç

```sh
limpid-lint                            # bulunulan klasörü denetler
limpid-lint --changed                  # yalnızca git'e eklenmiş dosyaları denetler
limpid-lint --since origin/main        # dalınızda değişen dosyaları denetler
limpid-lint --explain magic-index      # kuralın nedeni ve bir örnek
limpid-lint init                       # bütün kural ve ayarları içeren bir limpid-lint.toml yazar
```

Çıkış kodu kod temizse ya da yalnızca uyarı varsa 0, bulgu varsa 1, denetlenemeyen bir şey varsa 2 olur.

Bir yorum tek bir yeri susturur:

```rust
draw(3, true); // limpid-lint: allow(positional-bool)
```

Var olan bir projede bugünkü bulguları bir kez kaydedip sonrasında onlarla karşılaştırabilirsiniz:

```sh
limpid-lint --write-baseline limpid-baseline.json
limpid-lint --baseline limpid-baseline.json
```

## Sınırlar

- **Yalnızca sözdizimine bakar, türleri bilmez.** İstisnalar ada göre çalışır, bu yüzden bazı bulgular yanlış olur, bazı sorunlar da gözden kaçar.
- Makro tanımları ve kendi söz dizimi olan makrolar denetlenmez.
- `--fix` kodunuzu yeniden yazmaz. Yalnızca etkisi olmayan susturma yorumlarını siler.
- `--watch` her değişiklikten sonra bütün dosyaları yeniden denetler.
- SARIF çıktısı resmi şemaya karşı doğrulandı ama GitHub'a hiç yüklenmedi. Açıklamalar gerçek bir Actions çalışmasında denenmedi.
- Dosya adları bayt bayt karşılaştırılır. macOS'ta `ç`, `ş`, `ü` gibi harfler içeren adlarda bu fark yaratabilir.
- **Windows'ta henüz elle kullanılmadı.** Testler orada GitHub'ın Windows Server 2022 makinesinde koşar. Mac paketinin Intel bölümü Rosetta ile denendi, gerçek bir Intel Mac'te denenmedi.

Her kuralın neyi dışarıda bıraktığı [tam listededir](docs/usage.tr.md#sınırlar). Kılavuzda [Clippy ile karşılaştırma](docs/usage.tr.md#clippy-ile-karşılaştırma) da bulunur.

## Belgeler

- [Kullanım kılavuzu](docs/usage.tr.md): bütün kurallar ve ayarlar, çıktı biçimleri, susturma, Clippy ile karşılaştırma, nasıl çalıştığı ve sınırların tam listesi.
- [Değişiklikler](CHANGELOG.md) (İngilizce)
- [Güvenlik](SECURITY.md) (İngilizce)

## Katkı

Hataları ve önerilerinizi [issue](https://github.com/0furkancolak/limpid-lint/issues) olarak yazabilirsiniz. Değişiklik göndermeden önce `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` ve `cargo test --locked` komutlarının temiz geçmesi beklenir. Güvenlik sorunları herkese açık bir issue olarak yazılmamalıdır, nasıl özel olarak bildirileceği [SECURITY.md](SECURITY.md) dosyasındadır.

## Destek

Limpid Lint ücretsizdir. İşinize yarıyorsa [GitHub Sponsors](https://github.com/sponsors/nafrucom) üzerinden destek olabilirsiniz, olmasanız da bütün özellikler ücretsiz kalır.

## Lisans

[Apache-2.0](LICENSE). Programın içindeki kütüphanelerin lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır.

Geliştiren: [Nafru](https://nafru.com). Diğer konular için [iletişim sayfasını](https://nafru.com/tr/iletisim) kullanabilirsiniz.

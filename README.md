# limpid-lint

Okunaksız Rust kalıplarını bulan küçük bir komut satırı aracıdır. Kodu `syn` ile çözümler; her bulgu için dosyayı, satırı, kuralın adını ve kısa bir öneriyi yazar. Clippy'nin zaten yaptığı kontrolleri tekrarlamaz.

| Kural | Neyi bulur | `max` neyi sayar | Varsayılan |
|---|---|---|---|
| `positional-bool` | `render(page, true)` gibi adsız `true`/`false` argümanları | Bir çağrıda izin verilen adsız değer | 0 |
| `magic-index` | `row.2`, `fields[4]`, `&bytes[4..8]` gibi açıklamasız sayılar | Adsız kullanılabilen en büyük indeks | 0 |
| `large-test-module` | Kodun arasında duran büyük `#[cfg(test)] mod ... { }` blokları | Modülün satır sayısı | 50 |
| `long-method-chain` | Uzun metot zincirleri | Zincirdeki metot çağrısı | 6 |
| `long-closure-chain` | Closure alan çağrıların uzun zincirleri | Zincirde closure alan çağrı | 3 |

Sayı `max` değerini aşınca bulgu yazılır.

## Çalıştırma

Aracı bu klasörden kurabilirsiniz:

```sh
cargo install --path .
```

Sonra bir projenin içinde çalıştırabilirsiniz. Yol verilmezse bulunulan klasör taranır:

```console
$ limpid-lint
src/lib.rs:3:44: magic-index: tuple field `.2` has no name; destructure it or use a struct
src/lib.rs:6:31: positional-bool: `draw` gets a bare true/false; pass an enum variant or a named constant instead
src/lib.rs:7:35: long-method-chain: 8 method calls in one chain; name an intermediate result or extract a function
src/lib.rs:9:1: large-test-module: test module `tests` takes 82 lines here; move it to its own file
1 files checked, 4 findings, 0 errors
```

Bulgular standart çıktıya, özet ve hatalar standart hataya yazılır. `limpid-lint --help` kuralları ve varsayılanları listeler, `limpid-lint --version` sürümü yazar.

| Çıkış kodu | Anlamı |
|---|---|
| 0 | Temiz |
| 1 | En az bir bulgu var |
| 2 | Kontrol edilemeyen bir şey var: bozuk dosya, bozuk ayar, olmayan yol |

Bir dosya okunamazsa diğerleri yine kontrol edilir.

### Ayar dosyası

Araç, taranan her yol için o klasördeki `limpid-lint.toml` dosyasını, yoksa üst klasörlerdeki en yakın olanı kullanır. Böylece `limpid-lint /baska/proje` o projenin kendi ayarıyla çalışır. Kullanılan dosya standart hataya `settings: ...` satırıyla yazılır. `--config DOSYA` verilirse bütün yollar için yalnızca o dosya geçerlidir. Taranan klasörün altındaki alt projelerin ayar dosyaları okunmaz. Yazılmayan kurallar varsayılan değerle çalışır, bilinmeyen adlar hata sayılır.

```toml
[rules.magic-index]
max = 1
include-tests = true

[rules.long-method-chain]
enabled = false
```

`include-tests` bir kuralın test kodunda da çalışıp çalışmayacağını belirler. Varsayılan değer `magic-index` için `false`, diğer kurallar için `true` olur, çünkü testler küçük ve bilinen verilere sık sık `lines[1]` gibi erişir. `large-test-module` için `false` yazmak kuralı kapatmakla aynıdır. Test kodu sayılanlar:

- `#[cfg(test)]` veya `#[cfg(all(test, ...))]` taşıyan modüller ve işlevler, `#![cfg(test)]` ile başlayan dosyalar
- `#[test]` ve `#[tokio::test]` gibi `test` ile biten nitelikleri taşıyan işlevler
- Paketin içindeki `tests` klasörlerinde duran dosyalar ve adı `tests.rs` veya `test.rs` olan dosyalar

### Tek bir yeri susturma

```rust
// limpid-lint: allow(magic-index) alan sırası protokolde sabit
fn parse_header(bytes: &[u8]) -> u8 {
    bytes[4]
}

draw(3, true); // limpid-lint: allow(positional-bool)
```

- Kendi satırında duran yorum, hemen altında başlayan öğeyi, ifadeyi, `match` kolunu veya alan değerini kapsar. Öğenin nitelikleri (`#[...]`) varsa yorum onların üstünde durmalıdır. Virgülle ayrılmış makro argümanlarında da aynı şekilde çalışır.
- Kodun arkasındaki yorum yalnızca o satırı kapsar; `vec![` satırının sonundaki yorum alttaki argümanları kapsamaz. Bulgunun satırı ifadenin başladığı satırdır.
- Birden fazla kural virgülle ayrılabilir. Yanlış yazılmış kural adı sessizce geçilmez, hata olur.

## Clippy ile karşılaştırma

Karşılaştırma Clippy 0.1.97 ile yapıldı: lint listesi ve açıklamaları okundu, yukarıdaki kalıpları içeren bir örnek dosyada `all`, `pedantic`, `nursery` ve `restriction` grupları açılarak denendi.

| Konu | Clippy'de olan | Bu araçta |
|---|---|---|
| Uzun fonksiyon | `too_many_lines` | Yok, Clippy yeterli |
| Karmaşık fonksiyon | `cognitive_complexity`, `excessive_nesting` | Yok, Clippy yeterli |
| Karmaşık tür | `type_complexity` | Yok, Clippy yeterli |
| Tanımda çok `bool` | `fn_params_excessive_bools`, `struct_excessive_bools` | Yok, Clippy yeterli |
| Çağrıda adsız `true`/`false` | Karşılığı bulunmadı. Üstteki lint tanıma bakar ve varsayılan olarak üçten fazla `bool` ister; tek `bool` alan bir fonksiyonun `draw(3, true)` çağrısını bildirmez | `positional-bool` |
| Demette `row.2` | Karşılığı bulunmadı | `magic-index` |
| Dilimde `fields[4]` | `indexing_slicing` panik riskine bakar: `fields[CITY]` için de uyarır, sabit boyutlu dizide geçerli indeks için uyarmaz | `magic-index` yalnızca adsız sayıya bakar |
| `x.get(0)` | `get_first` | Yok, Clippy yeterli |
| Kod arasındaki test modülü | `items_after_test_module` yalnızca yerine, `tests_outside_test_module` modülün varlığına bakar. `inline_modules` boyuta bakmadan bütün satır içi modülleri bildirir | `large-test-module` satır eşiği kullanır ve yalnızca test modüllerine bakar |
| Uzun zincir | Karşılığı bulunmadı | `long-method-chain`, `long-closure-chain` |

`inline_modules` ile kısmi örtüşme vardır. Belgesi `#[cfg(test)]` modüllerini atladığını söyler, ama denemede `cargo clippy --all-targets` ile test modülünü de bildirdi. Hiç satır içi modül istemeyen bir projede o lint yeterli olabilir; bu kural kısa test modüllerine izin vermek içindir.

## Nasıl çalışır

1. `discover` verilen yollardaki `.rs` dosyalarını bulur. Gizli klasörleri, `Cargo.toml` yanındaki `target` klasörünü ve sembolik bağlantıları atlar.
2. `source` dosyayı okur ve `syn` ile sözdizimi ağacına çevirir. 1 MiB'den büyük veya UTF-8 olmayan dosyalar hata üretir. `nesting` aşırı iç içe kodu ayrıştırmadan önce reddeder, çünkü `syn` böyle bir dosyada yığını taşırıp programı çökertirdi.
3. `rules` altındaki her kural ağacı kendi modülünde gezer. `println!` gibi makroların içi, virgülle ayrılmış ifadelerden oluşuyorsa kontrol edilir.
4. `silence` yorumları bulur. Yorumlar ağaçta yer almadığı için iki token arasındaki metinde aranır; metin sabitlerinin içi yorum sanılmaz.
5. `test_code` test kodunun yerini bulur, `app` kapsam dışı ve susturulmuş bulguları eleyip kalanları satır sırasıyla yazar ve çıkış kodunu belirler.

Yanlış uyarıları azaltmak için bazı kullanımlar bilerek bildirilmez:

- `positional-bool`: tek argümanlı metotlar (`options.append(true)`), `Some(true)` gibi tek değerli kurucular, tek argümanlı `new`, `from`, `drop`, `black_box`, `set_...` ve `with_...` çağrıları, `bool` değerini veri olarak alan `store`, `insert`, `map_or`, `replace` gibi adlar.
- `magic-index`: `.0` ve `[0]`.
- `long-method-chain`: art arda gelen aynı metot (`command.arg(..).arg(..)`) bir kez sayılır.

Testler `cargo test` ile çalışır. Testlerden biri aracı kendi kaynak kodunda çalıştırır ve sonucun temiz olmasını bekler.

## Sınırlar

- Araç yalnızca sözdizimine bakar, türleri bilmez. Yukarıdaki istisnalar ada göre çalışır: kendi yazdığınız `insert(key, true)` metodu da bildirilmez, `HashMap<u32, _>` üzerinde `map[..]` gibi bir kullanım ise dilim sanılabilir.
- `positional-bool` tek argümanlı `parse(true)` metodunu ve `Window::new(true)` çağrısını bildirmez.
- `magic-index` `.get(4)` ve `.nth(4)` çağrılarına bakmaz. `max` en az 0 olduğu için `.0` ve `[0]` hiçbir ayarla bildirilemez.
- `macro_rules!` tanımlarının ve kendi söz dizimi olan makroların içi kontrol edilmez; bu makroların içindeki susturma yorumu yalnızca alttaki ilk satırı kapsar. `matches!` içinde yalnızca ilk argümana bakılır.
- `long-method-chain`, `Command::new(..).arg(..)` ve `X::builder()...build()` gibi kurucu zincirlerini de sayar. Bunları tür bilgisi olmadan güvenilir ayırt etmek mümkün değildir: `Command::new(..)` ile `Regex::new(..)` aynı görünür, `builder` ve `build` adları da yalnızca bir alışkanlıktır. Böyle bir zinciri yorumla susturabilir veya eşiği yükseltebilirsiniz.
- Test dosyaları ada göre tanınır. `#[cfg(test)] mod checks;` ile bağlanan `checks.rs` gibi bir dosya ve `#[rstest]` gibi başka nitelikler test kodu sayılmaz.
- `large-test-module` yalnızca `#[cfg(test)]` ve `#[cfg(all(test, ...))]` modüllerini tanır.
- Tek başına geçerli Rust dosyası olmayan `include!` parçaları, başında `---` bölümü olan cargo-script dosyaları ve yalnızca 2015 sürümünde geçerli sözdizimi ayrıştırılamaz. Bu dosyalar hata olarak yazılır ve çıkış kodu 2 olur.
- İç içelik sınırı token sayısından tahmin edilir: tek bir ifade 5.000 token'ı aşarsa, örneğin binlerce halkalı tek bir zincirse, dosya reddedilir. Uzun `match` blokları ve listeler etkilenmez.
- Susturma yalnızca `//` yorumuyla yapılır. Hiçbir bulguyu etkilemeyen susturma yorumları bildirilmez.
- Klasör dışlama ayarı, otomatik düzeltme ve JSON çıktısı yoktur.
- `target` dışında bir derleme klasörü kullanılıyorsa içindeki `.rs` dosyaları da taranır.
- Araç Linux'ta denendi. macOS'a özgü kod içermez, ancak macOS'ta denenmedi.

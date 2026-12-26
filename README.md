<p align="center"><img src="assets/logo/logo.svg" width="128" alt="limpid-lint logosu"></p>

# limpid-lint

[English](README.en.md)

Okunaksız Rust kalıplarını bulan küçük bir komut satırı aracıdır. Kodu `syn` ile çözümler; her bulgu için dosyayı, satırı, kuralın adını ve kısa bir öneriyi yazar. Clippy'nin zaten yaptığı kontrolleri tekrarlamaz.

| Kural | Neyi bulur | `max` neyi sayar | Varsayılan |
|---|---|---|---|
| `positional-bool` | `render(page, true)` gibi adsız `true`/`false` argümanları | Bir çağrıda izin verilen adsız değer | 0 |
| `magic-index` | `row.2`, `fields[4]`, `&bytes[4..8]` gibi açıklamasız sayılar | Adsız kullanılabilen en büyük indeks | 0 |
| `large-test-module` | Kodun arasında duran büyük `#[cfg(test)] mod ... { }` blokları | Modülün satır sayısı | 50 |
| `long-method-chain` | Uzun metot zincirleri | Zincirdeki metot çağrısı | 6 |
| `long-closure-chain` | Closure alan çağrıların uzun zincirleri | Zincirde closure alan çağrı | 3 |
| `unused-allow` | Hiçbir bulguyu susturmayan susturma yorumları | Bir yorumda izin verilen etkisiz kural adı | 0 |

Aşağıdaki kurallar yalnızca ayar dosyasında adı geçince çalışır (`[rules.long-condition]` satırı yeterlidir). Araca sonradan eklendikleri için varsayılan olarak kapalıdırlar; böylece bir güncelleme, geçen bir projeyi birden durdurmaz. `limpid-lint init` ile oluşturulan ayar dosyasında hepsi açıktır.

| Kural | Neyi bulur | `max` neyi sayar | Varsayılan |
|---|---|---|---|
| `long-match-arm` | Uzun `match` kolları | Koldaki satır | 20 |
| `long-condition` | Çok parçalı koşullar | Bir koşuldaki `&&` ve `\|\|` | 3 |
| `negated-name` | `is_not_ready`, `no_cache` gibi olumsuz adlı `bool` değerleri | Addaki olumsuz kelime | 0 |
| `short-name` | Uzun süre kullanılan tek harfli adlar | Adın tanımından son kullanımına kadar geçen satır | 15 |
| `large-tuple-return` | `-> (u32, u32, u32, u32)` gibi adsız büyük demet döndüren işlevler | Demetteki değer | 3 |
| `commented-out-code` | Yorum satırına alınmış kod | Bir yorumdaki kod satırı | 0 |

Sayı `max` değerini aşınca bulgu yazılır.

## Kurulum

**macOS ve Linux**, [Homebrew](https://brew.sh) ile. Mac paketi Apple Silicon ve Intel işlemcide çalışır:

```sh
brew install 0furkancolak/tap/limpid-lint
```

**Windows**, [Scoop](https://scoop.sh) ile:

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install limpid-lint
```

Kurulum dosyaları [son sürümün sayfasında](https://github.com/0furkancolak/limpid-lint/releases/latest): Windows için `-setup.exe`, Debian ve Ubuntu için `.deb`. Windows dosyası imzasız olduğu için ilk açılışta uyarı çıkar.

Paketten: macOS (Apple Silicon ve Intel), Linux (x86-64) veya Windows (x86-64) paketini [Releases](https://github.com/0furkancolak/limpid-lint/releases) sayfasından indirip açabilir, `limpid-lint` programını `PATH` içindeki bir klasöre koyabilirsiniz. Mac paketi imzalı ve Apple onaylıdır. Windows paketi imzasızdır, elle indirilirse Windows ilk açılışta uyarır.

Kaynaktan: kararlı bir Rust sürümü gerekir. Bu reponun klasöründe şu komutu çalıştırabilirsiniz:

```sh
cargo install --path . --locked
```

## Çalıştırma

Aracı bir projenin içinde çalıştırabilirsiniz. Yol verilmezse bulunulan klasör taranır:

```console
$ limpid-lint
src/lib.rs:3:44: magic-index: tuple field `.2` has no name; destructure it or use a struct
src/lib.rs:6:31: positional-bool: `draw` gets a bare true/false; pass an enum variant or a named constant instead
src/lib.rs:7:35: long-method-chain: 8 method calls in one chain; name an intermediate result or extract a function
src/lib.rs:9:1: large-test-module: test module `tests` takes 82 lines here; move it to its own file
1 files checked, 4 findings, 0 errors
```

Yukarıdaki kısa biçim, çıktı bir dosyaya veya başka bir programa gidince kullanılır. Terminalde kod satırı ve işaret de gösterilir:

```console
error[magic-index]: tuple field `.2` has no name; destructure it or use a struct
 --> src/lib.rs:3:48
  |
3 | pub fn city(row: (u32, u32, u32)) -> u32 { row.2 }
  |                                                ^
```

Bulgular standart çıktıya, özet ve hatalar standart hataya yazılır.

| Seçenek | Ne yapar |
|---|---|
| `--config DOSYA` | En yakın `limpid-lint.toml` yerine bu dosyayı kullanır |
| `--changed` | Yalnızca stage'deki dosyaları kontrol eder |
| `--since REF` | Yalnızca dalın değiştirdiği dosyaları kontrol eder |
| `--format BİÇİM` | Çıktı biçimini seçer |
| `--baseline DOSYA`, `--write-baseline DOSYA` | Eski bulguları kabul eder, yalnızca yenileri bildirir |
| `--stats` | Bulguları tek tek yazmak yerine kurala ve dosyaya göre sayar (en çok bulgusu olan 20 dosya) |
| `--diff`, `--fix` | Etkisiz susturma yorumlarını gösterir veya siler |
| `--watch` | Dosyalar değiştikçe yeniden kontrol eder, Ctrl+C ile durur |
| `--explain KURAL` | Kuralın nedenini, örneğini ve ayarlarını gösterir |
| `--completions KABUK` | bash, zsh veya fish için tamamlama betiği yazar |
| `--help`, `--version` | Seçenekleri ve kuralları veya sürümü yazar |

Birlikte anlamı olmayan seçenekler sessizce yok sayılmaz, hata olur.

| Çıkış kodu | Anlamı |
|---|---|
| 0 | Temiz veya yalnızca `warn` düzeyinde bulgu var |
| 1 | `error` düzeyinde en az bir bulgu var; `--diff` ile düzeltilecek bir şey var |
| 2 | Kontrol edilemeyen bir şey var: bozuk dosya, bozuk ayar, olmayan yol |

Bir dosya okunamazsa diğerleri yine kontrol edilir.

### Çıktı biçimleri

- `--format text`: bulgu başına bir satır. Terminal dışında varsayılan biçimdir.
- `--format pretty`: kod satırını ve işareti gösterir. Terminalde varsayılan biçimdir. Renkler yalnızca terminalde kullanılır ve `NO_COLOR` ortam değişkeni ile kapatılabilir.
- `--format json`: tek bir JSON belgesi. `files_checked`, `findings` (`file`, `line`, `column`, `rule`, `level`, `message`) ve `errors` (`file`, `message`) alanlarını içerir. Ayar dosyası bozuksa belge yazılmaz; hata standart hataya gider ve çıkış kodu 2 olur.
- `--format github`: GitHub Actions açıklamaları. `error` düzeyindeki bulgular `::warning`, `warn` düzeyindekiler `::notice` olur; `::error` kontrol edilemeyen dosyalar içindir. Yolların doğru eşleşmesi için aracı reponun kök klasöründe çalıştırabilirsiniz. GitHub bir adımda gösterilen açıklama sayısını sınırlar.
- `--format sarif`: kod tarama servislerinin okuduğu SARIF 2.1.0 belgesi.

### Commit öncesi kontrol

`limpid-lint --changed` yalnızca commit'e eklenmiş (stage'deki) `.rs` dosyalarını, stage'deki içerikleriyle kontrol eder. Çalışma klasöründe henüz eklenmemiş değişiklikler sonucu etkilemez. `.git/hooks/pre-commit` dosyası şöyle olabilir:

```sh
#!/bin/sh
exec limpid-lint --changed
```

Bu seçenek `git` komutunu kullanır ve bulunulan klasörün reposuna bakar. Ayar dosyası stage'den değil diskten okunur.

### Bir dalın değişikliklerini kontrol etme

`limpid-lint --since origin/main`, bulunulan dalın `origin/main` dalından ayrıldığı yerden bu yana değişen dosyaları kontrol eder. Diğer dala sonradan gelen değişiklikler sayılmaz. İçerik diskten okunur, bu yüzden commit edilmemiş değişiklikler de dahildir; git'e hiç eklenmemiş yeni dosyalar dahil değildir. CI'da reponun geçmişi de alınmalıdır (`actions/checkout` için `fetch-depth: 0`), yoksa ortak commit bulunamaz ve araç hata verir.

### Var olan bir projede başlama

Eski bulguları düzeltmeden yalnızca yenileri engellemek için bir liste oluşturabilirsiniz:

```sh
limpid-lint --write-baseline limpid-baseline.json
limpid-lint --baseline limpid-baseline.json
```

Listedeki bulgular yazılmaz ve çıkış kodunu etkilemez, kaç tane oldukları özette görünür. Bir bulgu satır numarasıyla değil dosyası, kuralı ve satırının metniyle tanınır; üstüne kod eklenmesi onu yeni yapmaz, satırın kendisi değişince yeniden bildirilir. Dosya adları listenin bulunduğu klasöre göre yazılır. `--write-baseline` listeyi baştan yazar, bu yüzden projenin tamamıyla çalıştırılması gerekir.

### Otomatik düzeltme

`--fix` yalnızca `unused-allow` bulgularını düzeltir: hiçbir şeyi susturmayan yorumu siler, bir kısmı gereken yorumda yalnızca gereksiz adları çıkarır. Diğer bulgular bir ad veya karar gerektirdiği için otomatik düzeltilmez. Kodun değişmediği, dosya yazılmadan önce token'lar karşılaştırılarak doğrulanır. Ardından kalan bulgular yazılır. `--diff` aynı değişiklikleri dosyalara dokunmadan `git apply` ile uygulanabilen bir fark olarak gösterir.

### Kabuk tamamlama

```sh
# bash: ~/.bashrc içine
eval "$(limpid-lint --completions bash)"
# zsh: ~/.zshrc içine, compinit satırından sonra
source <(limpid-lint --completions zsh)
# fish
limpid-lint --completions fish > ~/.config/fish/completions/limpid-lint.fish
```

### Ayar dosyası

`limpid-lint init`, bulunulan klasöre bütün kuralları ve açıklamalarını içeren bir `limpid-lint.toml` yazar. Var olan dosyayı değiştirmez. Adı `init` olan bir klasör `./init` yazılarak kontrol edilebilir.

Araç, taranan her yol için o klasördeki `limpid-lint.toml` dosyasını, yoksa üst klasörlerdeki en yakın olanı kullanır. Böylece `limpid-lint /baska/proje` o projenin kendi ayarıyla çalışır. Kullanılan dosya standart hataya `settings: ...` satırıyla yazılır. `--config DOSYA` verilirse bütün yollar için yalnızca o dosya geçerlidir. Taranan klasörün altındaki alt projelerin ayar dosyaları okunmaz. Yazılmayan ayarlar varsayılan değeri alır, bilinmeyen adlar hata sayılır.

```toml
exclude = ["generated/", "/src/bindings.rs"]
respect-gitignore = true

[rules.magic-index]
max = 1
include-tests = true

[rules.long-method-chain]
allowed-starts = ["Command::new", "builder", "Query::select"]

[rules.long-closure-chain]
enabled = false

[rules.long-condition]
level = "warn"

[[overrides]]
paths = ["examples/", "benches/"]
rules.magic-index.enabled = false
rules.positional-bool = { level = "warn", max = 1 }
```

`level` bir kuralın önemini belirler. Varsayılan değer `"error"` olur; `"warn"` yazılırsa bulgular yine gösterilir ama çıkış kodunu etkilemez.

`[[overrides]]` bazı dosyalara farklı kural ayarı verir. `paths` desenleri `exclude` ile aynı şekilde yazılır. Yalnızca yazılan değerler değişir, diğerleri genel ayardan gelir. Bir dosyaya birden fazla bölüm uyuyorsa sonraki geçerlidir.

`exclude` desenleri `.gitignore` satırları gibi yazılır ve ayar dosyasının klasöründen başlar; `--config` ile verilen dosyada bulunulan klasörden başlar. Dışlanan bir dosya, adı komut satırında verilse bile kontrol edilmez, çünkü commit araçları dosya adlarını tek tek verir.

Git reposunda `.gitignore` ile yok sayılan dosyalar taranmaz. Dosya sistemi büyük ve küçük harfi ayırmıyorsa (macOS'ta varsayılan) `.gitignore` desenleri de git'teki gibi ayırmaz; `exclude` ve `paths` desenleri her zaman ayırır. Yok sayma `respect-gitignore = false` ile kapatılabilir. Adı doğrudan verilen bir dosya `.gitignore` içinde olsa da kontrol edilir.

`allowed-starts` yalnızca `long-method-chain` için geçerlidir: bu çağrılardan biriyle başlayan zincirler bildirilmez. Adın son parçaları yeterlidir; `Command::new`, `std::process::Command::new(..)` ile de eşleşir. Varsayılan liste `["Command::new", "builder"]` değeridir, yazdığınız liste onun yerine geçer.

`include-tests` bir kuralın test kodunda da çalışıp çalışmayacağını belirler. Varsayılan değer `magic-index` için `false`, diğer kurallar için `true` olur, çünkü testler küçük ve bilinen verilere sık sık `lines[1]` gibi erişir. `large-test-module` için `false` yazmak kuralı kapatmakla aynıdır. Test kodu sayılanlar:

- `#[cfg(test)]` veya `#[cfg(all(test, ...))]` taşıyan modüller, işlevler ve `impl` blokları, `#![cfg(test)]` ile başlayan dosyalar
- `#[cfg(test)] mod checks;` ile bağlanan `checks.rs` dosyası ve onun altındaki modüller; `#[path = "..."]` ile başka ad verilen dosyalar da tanınır
- `#[test]`, `#[tokio::test]`, `#[rstest]`, `#[fixture]`, `#[test_case]`, `#[test_matrix]`, `#[quickcheck]`, `#[wasm_bindgen_test]` ve `#[bench]` taşıyan işlevler; niteliğin adındaki son parçaya bakılır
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
- Hiçbir şeyi susturmayan yorum `unused-allow` olarak bildirilir. Yorum yalnızca bazı platformlarda gerekliyse listeye `unused-allow` da eklenebilir. Kapalı bir kural için yazılmış yorumlar değerlendirilmez.

## Clippy ile karşılaştırma

Karşılaştırma Clippy 0.1.97 ile yapıldı: lint listesi ve açıklamaları okundu, yukarıdaki kalıpları içeren bir örnek dosyada `all`, `pedantic`, `nursery` ve `restriction` grupları açılarak denendi.

| Konu | Clippy'de olan | Bu araçta |
|---|---|---|
| Uzun fonksiyon | `too_many_lines` | Yok, Clippy yeterli |
| Karmaşık fonksiyon | `cognitive_complexity` | Yok, Clippy yeterli |
| Derin iç içe bloklar | `excessive_nesting`. `clippy.toml` içinde `excessive-nesting-threshold` yazılınca çalıştığı denendi | Yok, Clippy yeterli |
| Karmaşık tür | `type_complexity` | Yok, Clippy yeterli |
| Tanımda çok `bool` | `fn_params_excessive_bools`, `struct_excessive_bools` | Yok, Clippy yeterli |
| Çağrıda adsız `true`/`false` | Karşılığı bulunmadı. Üstteki lint tanıma bakar ve varsayılan olarak üçten fazla `bool` ister; tek `bool` alan bir fonksiyonun `draw(3, true)` çağrısını bildirmez | `positional-bool` |
| Demette `row.2` | Karşılığı bulunmadı | `magic-index` |
| Dilimde `fields[4]` | `indexing_slicing` panik riskine bakar: `fields[CITY]` için de uyarır, sabit boyutlu dizide geçerli indeks için uyarmaz | `magic-index` yalnızca adsız sayıya bakar |
| `x.get(0)` | `get_first` | Yok, Clippy yeterli |
| Kod arasındaki test modülü | `items_after_test_module` yalnızca yerine, `tests_outside_test_module` modülün varlığına bakar. `inline_modules` boyuta bakmadan bütün satır içi modülleri bildirir | `large-test-module` satır eşiği kullanır ve yalnızca test modüllerine bakar |
| Uzun zincir | Karşılığı bulunmadı | `long-method-chain`, `long-closure-chain` |
| Uzun `match` kolu | Karşılığı bulunmadı; `too_many_lines` bütün işleve bakar | `long-match-arm` |
| Uzun koşul | Karşılığı bulunmadı; `nonminimal_bool` yalnızca sadeleşebilen ifadeleri bildirir | `long-condition` |
| Olumsuz `bool` adı | Karşılığı bulunmadı | `negated-name` |
| Kısa ad | `many_single_char_names` (pedantic) aynı kapsamdaki adları sayar, `min_ident_chars` (restriction) adın ne kadar kullanıldığına bakmaz | `short-name` tanım ile son kullanım arasındaki uzaklığa bakar |
| Büyük demet dönüş türü | `type_complexity` denemede beş değerli `(u32, ..)` demetini bildirmedi | `large-tuple-return` |
| Yorum satırına alınmış kod | Karşılığı bulunmadı | `commented-out-code` |

`inline_modules` ile kısmi örtüşme vardır. Belgesi `#[cfg(test)]` modüllerini atladığını söyler, ama denemede `cargo clippy --all-targets` ile test modülünü de bildirdi. Hiç satır içi modül istemeyen bir projede o lint yeterli olabilir; bu kural kısa test modüllerine izin vermek içindir.

## Nasıl çalışır

1. `discover` verilen yollardaki `.rs` dosyalarını bulur. Gizli klasörleri, `Cargo.toml` yanındaki `target` klasörünü, sembolik bağlantıları, macOS'un bazı disklerde oluşturduğu `._ad.rs` üst veri dosyalarını, dışlanan ve git'in yok saydığı dosyaları atlar. `--changed` ile dosya listesi ve içerikler, `--since` ile yalnızca dosya listesi `git` üzerinden okunur. `project` her yol için ayar dosyasını bulur ve dosyaya özel ayarları uygular.
2. `source` dosyayı okur ve `syn` ile sözdizimi ağacına çevirir. 1 MiB'den büyük veya UTF-8 olmayan dosyalar hata üretir. `nesting` aşırı iç içe kodu ayrıştırmadan önce reddeder, çünkü `syn` böyle bir dosyada yığını taşırıp programı çökertirdi.
3. `rules` altındaki her kural ağacı kendi modülünde gezer. `println!` gibi makroların içi, virgülle ayrılmış ifadelerden oluşuyorsa kontrol edilir.
4. `comments` yorumları, `silence` bunların içindeki susturmaları bulur. Yorumlar ağaçta yer almadığı için iki token arasındaki metinde aranır; metin sabitlerinin içi yorum sanılmaz.
5. `test_code` ve `test_files` test kodunun yerini bulur, `checker` kapsam dışı ve susturulmuş bulguları eler. `baseline` bilinen bulguları çıkarır, `report` kalanları satır sırasıyla yazar, `app` çıkış kodunu belirler.
6. `fix` düzeltilmiş satırları hesaplar, `diff` onları gösterir, `replace_file` dosyayı tek adımda değiştirir. `watch` dosyaların boyutunu ve değişme zamanını saniyede iki kez karşılaştırır.

Yanlış uyarıları azaltmak için bazı kullanımlar bilerek bildirilmez:

- `positional-bool`: tek argümanlı metotlar (`options.append(true)`), `Some(true)` gibi tek değerli kurucular, tek argümanlı `new`, `from`, `drop`, `black_box`, `set_...` ve `with_...` çağrıları, `bool` değerini veri olarak alan `store`, `insert`, `map_or`, `replace` gibi adlar.
- `magic-index`: `.0` ve `[0]`.
- `negated-name` ve `large-tuple-return`: bir trait uygulamasındaki işlevler, çünkü imzayı trait belirler.
- `commented-out-code`: belge yorumları, `/* */` yorumları ve içinde ``` geçen yorumlar.
- `long-method-chain`: art arda gelen aynı metot (`command.arg(..).arg(..)`) bir kez sayılır.

Testler `cargo test` ile çalışır. Testlerden biri aracı kendi kaynak kodunda çalıştırır ve sonucun temiz olmasını bekler.

## Sınırlar

- Araç yalnızca sözdizimine bakar, türleri bilmez. Yukarıdaki istisnalar ada göre çalışır: kendi yazdığınız `insert(key, true)` metodu da bildirilmez, `HashMap<u32, _>` üzerinde `map[..]` gibi bir kullanım ise dilim sanılabilir.
- `positional-bool` tek argümanlı `parse(true)` metodunu ve `Window::new(true)` çağrısını bildirmez.
- `magic-index` `.get(4)` ve `.nth(4)` çağrılarına bakmaz. `max` en az 0 olduğu için `.0` ve `[0]` hiçbir ayarla bildirilemez.
- `macro_rules!` tanımlarının ve kendi söz dizimi olan makroların içi kontrol edilmez; bu makroların içindeki susturma yorumu yalnızca alttaki ilk satırı kapsar. `matches!` içinde yalnızca ilk argümana bakılır.
- `long-method-chain` kurucu zincirlerini türden değil addan tanır: `Command::new(..)` ile `Regex::new(..)` tür bilgisi olmadan aynı görünür. Bu yüzden istisnalar `allowed-starts` listesindedir ve listedeki bir çağrıyla başlayan zincir, sonuna ne eklenirse eklensin bildirilmez.
- `#[path = "..."] mod x;` bildirimi dosyanın kendi klasöründe ve bir üst klasörde aranır; daha uzaktaki bir dosyadan bağlanan test dosyası tanınmaz. Satır içi bir modülün içinden bağlanan dosyaların test olduğu da anlaşılmaz. `proptest!` gibi makroların içi de test kodu olarak tanınmaz.
- `large-test-module` yalnızca `#[cfg(test)]` ve `#[cfg(all(test, ...))]` modüllerini tanır.
- Tek başına geçerli Rust dosyası olmayan `include!` parçaları, başında `---` bölümü olan cargo-script dosyaları ve yalnızca 2015 sürümünde geçerli sözdizimi ayrıştırılamaz. Bu dosyalar hata olarak yazılır ve çıkış kodu 2 olur.
- İç içelik sınırı token sayısından tahmin edilir: tek bir ifade 5.000 token'ı aşarsa, örneğin binlerce halkalı tek bir zincirse, dosya reddedilir. Uzun `match` blokları ve listeler etkilenmez.
- Susturma yalnızca `//` yorumuyla yapılır.
- `--fix` susturma yorumu dışında bir şey düzeltmez. Yorumun açıklaması sonraki satırda ayrı bir yorum olarak sürüyorsa o satır kalır.
- `commented-out-code` yorumun Rust kodu olarak çözümlenip çözümlenmediğine bakar; koda çok benzeyen bir açıklama yanlış bildirilebilir, yarım kalmış kod gözden kaçabilir. `negated-name` İngilizce kelimelere bakar.
- `--watch` her değişiklikten sonra bütün dosyaları yeniden kontrol eder, sonuçları saklamaz. Yaklaşık 880 dosyalık bir denemede tam kontrol Linux'ta 6 saniye kadar sürdü.
- `--watch` boyutu ve değişme zamanı aynı kalan bir değişikliği fark etmez.
- `--baseline` listesi yalnızca verilen yollardaki dosyaları değerlendirir; silinen dosyaların eski kayıtları listede kalır ve bildirilmez.
- SARIF çıktısı resmi şemaya karşı doğrulandı, ancak GitHub kod taramasına yüklenerek denenmedi.
- Tamamlama betikleri Linux'ta bash 5.2, zsh ve fish ile, macOS'ta sistemle gelen bash 3.2 ve zsh 5.9 ile denendi. fish macOS'ta denenmedi.
- `--changed` ve `--since` başka bir reponun yolunu kabul etmez. `--since` git'e eklenmemiş dosyaları görmez. Diskte olmayan bir yol git'in index'inde veya karşılaştırılan değişikliklerde (örneğin silinmiş olarak) varsa hata sayılmaz, yoksa çıkış kodu 2 olur.
- GitHub açıklamaları gerçek bir Actions çalışmasında denenmedi, yalnızca yazılan metin test edildi.
- `target` dışında bir derleme klasörü kullanılıyorsa ve `.gitignore` içinde değilse içindeki `.rs` dosyaları da taranır.
- Dosya adları bayt bayt karşılaştırılır. macOS'ta `ç`, `ş`, `ü` gibi harfler bir dosya adında iki parçalı (NFD) durabilir; böyle bir ad `exclude`, `paths` ve `.gitignore` içindeki tek parçalı (NFC) yazımla eşleşmez, `--since` ile `--baseline` birlikte kullanıldığında da eski bulgular yeni görünür. Bu dosyalar yine de kontrol edilir.
- `--fix` dosyayı yenisiyle değiştirir; izinler korunur, Finder etiketleri gibi ek öznitelikler korunmaz.
- Araç Linux'ta ve macOS 27.3'te (Apple M4) kaynaktan derlenerek denendi. macOS'ta testler, bütün çıktı biçimleri, `--changed`, `--since`, `--baseline`, `--diff`, `--fix`, `--watch` ve exFAT disk üzerinde tarama çalıştırıldı. `cargo install` geçici bir klasöre yapılarak denendi. Hız ayrıca ölçülmedi. Mac paketinin Intel bölümü Rosetta ile denendi, gerçek bir Intel Mac'te denenmedi.
- Windows'ta testler GitHub'ın Windows Server 2022 makinesinde koşar, araç orada elle kullanılmadı. Raporlardaki yollar `\` ile yazılır; `--baseline` dosyasında, SARIF çıktısında ve `--diff` yamasında ise her sistemde `/` kullanılır. PowerShell için tamamlama betiği yoktur.

## Lisans

[Apache-2.0](LICENSE). Programın içindeki kütüphanelerin lisansları [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) dosyasındadır. Değişiklikler [CHANGELOG.md](CHANGELOG.md) içinde yazılır.

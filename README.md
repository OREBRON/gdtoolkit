# gdtoolkit

**Yapay zekâ agent'larının Godot kodunu sade tutması için bir komut satırı aracı.** GDScript (`.gd`) ve
Godot shader (`.gdshader`, `.gdshaderinc`) kodunun karmaşıklığını ve boyutunu ölçer, sınırı aşan
fonksiyon ve dosyaları en kötüden başlayarak listeler. Agent kendi yazdığı kodu denetler, neyi
sadeleştireceğini görür ve sonucu yeniden ölçer.

Godot kurulumu gerektirmez. Kaynak kodu yalnızca okur; değiştirmez, çalıştırmaz.

## Agent ile kullanım

1. Aracı kur (güncel Rust ve bir C derleyicisi gerekir):

   ```bash
   cargo install --locked --git https://github.com/OREBRON/gdtoolkit
   ```

2. Projendeki `AGENTS.md` ya da `CLAUDE.md` dosyasına şunu ekle:

   ```markdown
   ## Code complexity

   - Before you use gdtoolkit for the first time, read the output of `gdtoolkit --help-llm`.
   - After you change .gd or .gdshader files, run `gdtoolkit` on those files and simplify what
     your change put over a limit.
   ```

3. Projede eski ihlaller varsa önce bir [baseline](#baseline) kaydet ve yukarıdaki komutu
   `gdtoolkit --baseline complexity.json` olarak yaz. Agent böylece yalnızca yeni ya da kötüleşen
   koda bakar.

`gdtoolkit --help-llm` agent'a çıktının nasıl okunacağını, metriklerin nasıl düşürüleceğini, iş akışını
ve kuralları anlatır. Kılavuz İngilizcedir, metni `src/guide.md` içindedir. İnsanlar için `--help` var.

Agent'lar düşünülerek verilen kararlar:

- **Kısa çıktı:** Her ihlal tek satırdır, yalnızca aşılan metrikleri yazar. Varsayılan olarak en kötü
  50 ihlal gösterilir, bağlam gereksiz dolmaz.
- **Net sonuç:** İlk satır `PASS` ya da `FAIL` ile başlar, [çıkış kodu](#komutlar) da aynı sonucu verir.
- **Susturma yorumu yok:** Koda yazılan bir yorumla ihlal gizlenemez.
- **Baseline gevşemez:** Var olan bir baseline'a yeni ihlal eklenemez, kayıtlı değer yükseltilemez.

Agent yine de `gdtoolkit.toml` dosyasını değiştirebilir ya da baseline'ı silebilir. Kılavuz, sen
istemedikçe bunu yasaklar ama araç engelleyemez; bu iki dosyadaki değişiklikleri incelemeden kabul etme.

## Komutlar

```bash
gdtoolkit                          # bulunduğun klasör, en kötü 50 ihlal
gdtoolkit player.gd scripts/       # yalnızca bu dosya ve klasörler
gdtoolkit --all player.gd          # sorunsuzlar dahil bütün değerler
gdtoolkit --max-cognitive 20       # sınırı bu çalıştırma için değiştir
```

Çıkış kodu: `0` sınır aşılmadı, `1` en az bir sınır aşıldı, `2` hata.
`.gitignore` kapsamındaki dosyalar, gizli klasörler ve `addons/` atlanır.

## Çıktı

Varsayılan çıktı, agent'ların ve insanların rahat okuyacağı kısa bir metindir. Sonuç ve sınırlar
en üsttedir, ardından en kötüden başlayarak her ihlal kendi satırında gelir:

```text
FAIL: 120 over the limit, 7 accepted by the baseline, in 90 files. Showing the 50 worst; use --limit 0 for all, or pass a path.
Limits: cognitive 15, cyclomatic 10, function-lines 50, parameters 5, nesting 4, file-lines 500
player.gd:36 _process: cognitive 84, nesting 5
enemy.gd:20 attack: cognitive 53 (baseline 52)
```

| Seçenek | Etkisi |
|---|---|
| `--limit N` | En kötü N ihlali gösterir. Varsayılan 50, `0` hepsi |
| `--all` | Sorunsuzlar dahil her şeyi bütün metrikleriyle listeler |
| `--exclude KALIP` | Kalıba uyan dosyaları atlar, tekrarlanabilir |
| `--include-addons` | Normalde atlanan `addons/` klasörlerini de denetler |
| `--format text` | Varsayılan metin |
| `--format json` | Tek JSON belgesi |
| `--format jsonl` | İlk satırda özet, sonra her satırda bir ihlal |

`--limit` bütün biçimlerde geçerlidir. Betiklerde bütün ihlaller gerekiyorsa `--limit 0` kullan.
Çıkış kodu, gösterilmeyenler dahil bütün ihlallere bakar.

### JSON ve JSONL

`--format jsonl`:

```json
{"passed":false,"summary":{"files":90,"functions":800,"failed":120,"accepted":7,"shown":50,"hidden":70,"skipped_addons":0,"excluded":0},"limits":{"cognitive":15,"cyclomatic":10,"function-lines":50,"parameters":5,"nesting":4,"file-lines":500},"syntax_errors":[]}
{"path":"player.gd","line":36,"name":"_process","cognitive":84,"nesting":5}
{"path":"enemy.gd","line":20,"name":"attack","cognitive":53,"baseline":{"cognitive":52}}
```

`--format json` aynı alanları tek belgede verir, ihlaller `findings` listesindedir.

- İhlalde yalnızca aşılan metrikler bulunur. `baseline`, baseline'ın yükselttiği sınırları gösterir.
- `--all` ile bütün metrikler ve `status` (`ok`, `accepted`, `failed`) eklenir.
- `syntax_errors`, sonucu yanlış olabilecek dosyaları listeler.
- Hatalar (çıkış kodu `2`) her biçimde düz metin olarak stderr'e yazılır.

## Metrikler

| Metrik | Seçenek | Varsayılan sınır | Ne sayılır |
|---|---|---|---|
| `cognitive` | `--max-cognitive` | 15 | [Puanlama](#puanlama) |
| `cyclomatic` | `--max-cyclomatic` | 10 | [Puanlama](#puanlama) |
| `function-lines` | `--max-function-lines` | 50 | Fonksiyonun kod satırları, imza dahil |
| `parameters` | `--max-parameters` | 5 | Fonksiyonun parametreleri |
| `nesting` | `--max-nesting` | 4 | En derindeki iç içe blok; `match` kolları ve ternary ayrıca sayılmaz |
| `file-lines` | `--max-file-lines` | 500 | Dosyanın kod satırları; raporda `<file>` adıyla görünür |

Boş satırlar ve yorumlar satır sayısına girmez. Sınıra eşit değer geçer, üstü ihlaldir.

## Proje ayarları

Projenin kök klasörüne konan `gdtoolkit.toml` her çalıştırmada okunur. Bütün alanlar isteğe bağlıdır:

```toml
exclude = ["tests", "*_generated.gd"]
include-addons = false

[limits]
cognitive = 20
file-lines = 800
```

- Dosya, verilen ilk yolun klasöründen başlayarak yukarı doğru aranır; en yakındaki kullanılır.
- `exclude` kalıpları `.gitignore` kurallarıyla yazılır: `tests` her düzeydeki `tests` klasörünü,
  `/tests` yalnızca kökteki klasörü atlar. Dosyadaki kalıplar dosyanın klasörüne, `--exclude`
  kalıpları çalışılan klasöre göredir. İkisi birlikte uygulanır.
- Varsayılan olarak `tests` dahil hiçbir kalıp atlanmaz; yalnızca `addons/` atlanır.
- Komut satırında açıkça verilen dosya ya da klasör, kalıba uysa bile denetlenir.
- Sınırlarda öncelik sırası: komut satırı, feature flag, `gdtoolkit.toml`, varsayılan.
- Bilinmeyen bir alan ya da hatalı değer hatadır (çıkış kodu `2`).

## Baseline

Mevcut bir projede eski ihlalleri kaydedip yalnızca yeni ya da kötüleşen dosya ve fonksiyonlarda hata almak için:

```bash
gdtoolkit --write-baseline complexity.json .   # bir kez çalıştır, dosyayı commit et
gdtoolkit --baseline complexity.json .         # CI'da çalıştır
```

- Kayıtlı bir fonksiyon, kaydedilen değeri aşmadıkça geçer. Diğerleri normal sınırlara tabidir.
- Fonksiyonlar satır numarasıyla değil, dosya ve adla eşleşir. Adı ya da dosyası değişen fonksiyon
  yeni sayılır.
- Yollar baseline dosyasının klasörüne göre saklanır; dosyayı projenin kök klasörüne koy.
- Kaydedildikten sonra eklenen bir metrik için normal sınır geçerlidir.
- Dosya zaten varsa `--write-baseline` onu yalnızca sıkılaştırır: düşen değerleri indirir, düzelen
  fonksiyonları ve silinen dosyaları çıkarır. Yeni ihlal eklemez, değer yükseltmez; böyle ihlaller
  varsa sayısını yazar ve `1` ile çıkar.
- Taranmayan ya da söz dizimi hatası olan dosyaların kayıtlarına dokunulmaz.
- Baseline'ı bilerek sıfırlamak için dosyayı silip yeniden oluştur.

## Feature flag'ler

Ayarlar [OpenFeature](https://openfeature.dev) ile okunur. Varsayılan provider ortam değişkenleridir;
flagd, OFREP vb. için `src/flags.rs` içindeki provider'ı değiştirmek yeterlidir.
Komut satırı seçenekleri flag'lerden, flag'ler `gdtoolkit.toml`'dan önceliklidir.

| Flag | Ortam değişkeni | Varsayılan |
|---|---|---|
| `cognitive-threshold` | `GDTOOLKIT_COGNITIVE_THRESHOLD` | `15` |
| `cyclomatic-threshold` | `GDTOOLKIT_CYCLOMATIC_THRESHOLD` | `10` |
| `function-lines-threshold` | `GDTOOLKIT_FUNCTION_LINES_THRESHOLD` | `50` |
| `parameters-threshold` | `GDTOOLKIT_PARAMETERS_THRESHOLD` | `5` |
| `nesting-threshold` | `GDTOOLKIT_NESTING_THRESHOLD` | `4` |
| `file-lines-threshold` | `GDTOOLKIT_FILE_LINES_THRESHOLD` | `500` |
| `shader-analysis` | `GDTOOLKIT_SHADER_ANALYSIS` | `true` |

## Puanlama

| Yapı | Cognitive | Cyclomatic |
|---|---|---|
| `if`, döngü, ternary | 1 + iç içelik | 1 |
| `elif` / `else if` | 1 | 1 |
| `else` | 1 | 0 |
| `match` / `switch` | 1 + iç içelik | 0 |
| `match` / `switch` kolu (`_`, `var x`, `default` hariç) | 0 | 1 |
| `when` koşulu | 0 | 1 |
| `and` / `or` | aynı operatörün her dizisi için 1 | her operatör için 1 |
| Kendini doğrudan çağırma | fonksiyon başına 1 | 0 |
| Lambda | yalnızca iç içeliği artırır | 0 |

Cognitive kuralları SonarSource tanımını izler; `match`, `when` ve lambda GDScript'e uyarlanmıştır.
Lambda'lar içinde bulundukları fonksiyona sayılır. Dolaylı özyineleme ve shader `#if` blokları sayılmaz.

Gramerin tanımadığı sözdiziminde (örneğin `$%Dugum`) dosya için uyarı basılır; o dosyanın sonuçları
yaklaşık olabilir.

## Geliştirme

```bash
cargo run --release -- yol/proje
cargo test
cargo clippy --all-targets
```

Projenin kendi kodu için sınırlar `clippy.toml` içindedir.

## Künye

- **Sürüm:** 0.1.0
- **Şirket:** OREBRON
- **Yazar:** Ozan Yıldız

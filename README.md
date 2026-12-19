# gdtoolkit

GDScript (`.gd`) ve Godot shader (`.gdshader`, `.gdshaderinc`) kodunun karmaşıklığını ve boyutunu
ölçer. Godot kurulumu gerektirmez.

```bash
cargo run --release -- yol/proje          # yalnızca sınırı aşanlar
cargo run --release -- --all yol/proje    # bütün dosyalar ve fonksiyonlar
cargo run --release -- --max-cognitive 20 --max-cyclomatic 12 yol/proje
```

Çıkış kodu: `0` sınır aşılmadı, `1` en az bir sınır aşıldı, `2` hata.
`.gitignore` kapsamındaki dosyalar ve gizli klasörler atlanır.

## Çıktı

Her satır tek başına anlaşılır, son satır sonucu verir:

```text
player.gd:36: FAIL _process: cognitive 84 (limit 15), nesting 5 (limit 4)
enemy.gd:20: FAIL attack: cognitive 53 (baseline limit 52)
RESULT: FAIL: 2 over the limit, 7 accepted by the baseline, 120 functions in 14 files
```

`--format json` aynı raporu JSON olarak basar:

```json
{
  "passed": false,
  "summary": { "files": 14, "functions": 120, "failed": 2, "accepted": 7 },
  "limits": { "cognitive": 15, "nesting": 4 },
  "findings": [
    {
      "path": "player.gd",
      "line": 36,
      "name": "_process",
      "status": "failed",
      "metrics": {
        "cognitive": { "score": 84, "limit": 15, "exceeded": true },
        "nesting": { "score": 5, "limit": 4, "exceeded": true }
      }
    }
  ],
  "syntax_errors": []
}
```

Örnek kısaltılmıştır; `limits` ve `metrics` ilgili bütün metrikleri içerir. `findings` yalnızca
ihlalleri listeler, `--all` ile hepsini. `status`: `failed`, `accepted` (baseline kabul etti) ya da `ok`.
Hatalar (çıkış kodu `2`) her iki biçimde de düz metin olarak stderr'e yazılır.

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
- Kaydedildikten sonra eklenen bir metrik için normal sınır geçerlidir; gerekirse baseline'ı yeniden yaz.
- `--write-baseline` dosyayı baştan yazar. Kodu iyileştirdikten sonra, her zamanki yollarla yeniden
  çalıştırırsan izin verilen değerler de düşer.

## Feature flag'ler

Ayarlar [OpenFeature](https://openfeature.dev) ile okunur. Varsayılan provider ortam değişkenleridir;
flagd, OFREP vb. için `src/flags.rs` içindeki provider'ı değiştirmek yeterlidir.
Komut satırı seçenekleri flag'lerden önceliklidir.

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
cargo test
cargo clippy --all-targets
```

Projenin kendi kodu için sınırlar `clippy.toml` içindedir.

## Künye

- **Sürüm:** 0.1.0
- **Şirket:** OREBRON
- **Yazar:** Ozan Yıldız

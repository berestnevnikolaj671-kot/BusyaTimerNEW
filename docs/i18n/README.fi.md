<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · **🇫🇮 Suomi** · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** on minimalistinen, nopea ja yksityisyyttä kunnioittava ajastin Androidille.
Käyttöliittymä, ajastinlogiikka, teemat, lokalisointi ja asetukset on kirjoitettu kokonaan uudelleen **Rustilla (OpenGL ES 2.0 + NativeActivity)**, ja ohut **Java**-kerros hoitaa vain järjestelmäoikeudet, taustapalvelun, ilmoitukset, hälytysäänen ja järjestelmäfontit.

## Ominaisuudet

- **Natiivi Rust-käyttöliittymä**: reunanpehmennetty SDF-geometrian renderöinti OpenGL ES 2.0:lla ilman WebView-komponenttia tai ulkoisia kirjastoja.
- **Tausta-ajo**: Android `ForegroundService` + `PARTIAL_WAKE_LOCK`, pysyvä ilmoitus reaaliaikaisella lähtölaskennalla ja pysäytyspainikkeella.
- **Äänimerkki ja värinä**: 5-pulssinen `800 Hz` -merkkiääni (kuten alkuperäisessä versiossa) ja värinä nollaan päästessä myös taustalla.
- **Älykäs ajan syöttö**: selkeä ikkuna tunneille, minuuteille, sekunneille, `−`/`+`-painikkeille ja sisäänrakennetulle numeronäppäimistölle.
- **3 teemaa**: Vaalea 🌞, Tumma 🌛 ja Sininen 🔵.
- **33 käyttöliittymäkieltä**: täydellinen käännös kaikista painikkeista, asetuksista, teemoista ja oikeudellisesta alatunnisteesta (kyrillinen, CJK, heprea, armenia, georgia ja emojit).
- **Joustavat aikayksiköt**: kytkimet tuntien, minuuttien, sekuntien ja millisekuntien näyttämiseen.
- **Asetusten tallennus**: teema, kieli, aikayksiköt ja aloitusarvo tallennetaan paikallisesti laitteeseen.
- **Yksityisyys**: 0 mainosta, 0 seurainta, 0 verkkopyyntöä.

## Projektin rakenne

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Projektin dokumentaatio
├── Cargo.toml                  # Rust-paketin asetukset
├── .gitignore
├── .github/workflows/build.yml # CI-testit
├── src/                        # Rust-lähdekoodi (UI ja logiikka)
│   ├── lib.rs                  # ANativeActivity-aloituskohta ja renderöintisilmukka
│   ├── app.rs                  # Näkymä, modaali-ikkunat, kosketus ja asetukset
│   ├── timer.rs                # Lähtölaskentamoottori ja muotoilu
│   ├── theme.rs                # Light / Dark / Blue -paletit
│   ├── i18n.rs                 # Käännökset 33 kielelle
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-renderöijä ja tekstivälimuisti
│   ├── jni_bridge.rs           # JNI-kääre järjestelmäkutsuille
│   └── ffi.rs                  # Android NDK-, EGL-, GLES2- ja JNI-FFI-sidonnat
├── android/                    # Android-alustakerros (tausta-ajo ja oikeudet)
│   ├── AndroidManifest.xml     # Luvat, MainActivity ja TimerForegroundService
│   ├── res/                    # Resurssit ja sovelluskuvakkeet (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity-aliluokka, luvat, järjestelmäpalkit
│       ├── TimerForegroundService.java # Tausta-ajastin, WakeLock, ilmoitukset ja ääni
│       └── TextRenderer.java           # UTF-8- ja emoji-rasterointi järjestelmäfonteilla
└── scripts/
    └── build-apk.sh            # Toistettava APK-käännösskripti
```

## Kääntäminen

### Vaatimukset

- `rustc` kohteella `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Testit (Rust)

```bash
cargo test --lib
```

### APK:n rakentaminen

```bash
bash scripts/build-apk.sh
```

Valmis allekirjoitettu tiedosto ilmestyy polkuun `BusyaTimer.apk`.

## Lisenssi

Julkaistu lisenssillä [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*

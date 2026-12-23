# Compass

Hızlı dosya gezgini. Tek Rust çekirdeği, tek arayüz: Windows, Linux, macOS, Android ve tarayıcı.

![Compass, Windows](assets/ekran/windows.png)

## Neler var

- **Gezinme:** liste, simge ve sütun görünümü, sekmeler, ikili panel, hızlı bakış (Boşluk), klavyeyle tam kullanım, koyu/açık tema, telefonda iOS tarzı düzen
- **Arama:** bellek içi indeks, Türkçe harf duyarsız. `ext:pdf boyut:>10mb tarih:7g tür:resim yol:projeler *.txt -taslak "tam ifade"`
- **Dosya işlemleri:** duraklatma/iptal, çakışma seçenekleri, geri alma, çöp kutusu, toplu yeniden adlandırma, zip, sağlama değeri
- **Yedekleme:** artımlı, tekrarsız, sıkıştırılmış; zamanlama, saklama sayısı, doğrulama, tek dosya geri yükleme
- **Aktarım:** QR/PIN ile telefondan tarayıcıyla bağlanma, cihazdan cihaza gönderme
- **Önizleme:** fotoğraf, video, PDF, ses kapağı, Office belgesi, metin ve uygulama simgeleri; klasörlerin içindeki resimler
- **Sekmeler:** Ctrl+T yeni, Ctrl+W kapat, Ctrl+Shift+T geri aç, Ctrl+Tab geçiş; tarayıcıda Alt+T, Alt+W, Alt+1–9. Sürükleyerek sıralanır, yeniden açılışta korunur
- **FTP sunucusu:** seçilen klasörü aynı ağdaki cihazlara açar; parola, salt okunur ya da yazılabilir kip
- **Araçlar:** disk analizi, kopya bulucu, klasör eşitleme, metin düzenleyici

## Kurulum

Dosyalar [Sürümler](../../releases/latest) sayfasındadır.

| Platform | Dosya | Nasıl |
|---|---|---|
| Windows 10/11 | `Compass-Kurulum-*.exe` | Çalıştırın. Yönetici izni istemez. İsterseniz kurulumda "Varsayılan dosya gezgini yap" kutusunu işaretleyin |
| Android 8+ (arm64, x86_64) | `Compass-*.apk` | Telefonda açın, "tüm dosyalara erişim" iznini verin |
| Linux masaüstü | `Compass-*-linux-x64.tar.gz` | `./compass`: Chromium tabanlı tarayıcı varsa ayrı pencerede, yoksa varsayılan tarayıcıda açılır |
| Linux sunucu | `linux-x64` ya da `linux-arm64` arşivi | `sudo ./kur-linux.sh /srv/dosyalar` (systemd) |
| Docker | linux arşivi | `COMPASS_PASSWORD=... docker compose up -d` |
| macOS | kaynak | `cargo build --release` (Mac gerekir, denenmedi) |

Sessiz kurulum: `Compass-Kurulum-*.exe /S`, varsayılan gezgin olarak: `/S /VARSAYILAN`.

**Varsayılan dosya gezgini:** Ayarlar sayfasından da açılıp kapatılır. Klasörler, sürücüler ve Win+E Compass ile açılır. Bazı programların "klasörde göster" komutu Windows Gezgini'ni doğrudan çağırır ve bundan etkilenmez.

Sunucuyu elle başlatma:

```
COMPASS_PASSWORD=ilk-parola ./compass-server serve --root /srv/dosyalar --port 7860
```

Sunucu HTTP konuşur. İnternete açacaksanız önüne HTTPS koyun, örneğin Caddy ile:

```
dosya.ornek.com {
    reverse_proxy 127.0.0.1:7860
}
```

Bu durumda sunucuyu `--bind 127.0.0.1` ile başlatın.

## Bilinen sınırlar

- Yedekler **şifrelenmez**; hedef diski siz koruyun.
- Cihazlar arası aktarım yerel ağda şifresiz HTTP'dir. Güvenmediğiniz ağda açmayın.
- FTP şifresizdir; parola da ağda açık gider. Yalnızca yerel ağ adreslerinden (IPv4) bağlantı kabul edilir. Güvenmediğiniz ağda açmayın. Docker içinde kullanılamaz (veri bağlantıları rastgele kapı kullanır).
- Compass’ı kaldırmak ayarlarınızı ve arama indeksini (`%LOCALAPPDATA%\Compass`) silmez.
- Zamanlanmış yedek yalnızca uygulama ya da sunucu açıkken çalışır.
- Android sistemi arka plandaki uygulamayı durdurabilir; uzun aktarımda uygulama önde kalsın.
- Exe ve APK mağaza sertifikasıyla imzalı değildir; Windows ve Android ilk açılışta uyarır.
- Arayüz yalnızca Türkçe.

## Geliştirme

```
cargo test --lib --no-default-features     # çekirdek testleri
node e2e/test.js <compass-server>           # headless uçtan uca (playwright-core, CHROME=tarayıcı yolu)
COMPASS_HIDDEN=1 compass                     # pencere göstermeden açılış ölçümü
deploy/paketle.sh                            # tüm paketler (Windows + Git Bash, NSIS, NDK, JDK 21)
```

`src/index.rs` indeks, `search.rs` arama, `fsops.rs` dosya işlemleri, `backup.rs` yedek, `tools.rs` araçlar, `api.rs` HTTP, `ui/` arayüz.
APK imza anahtarı `~/.pusula-tools/pusula.keystore` dosyasıdır. Saklayın: kaybolursa var olan kurulum güncellenemez.

# PDPI — GoodbyeDPI Yönetici (Tek Dosya Rust Wrapper)

**PDPI**, `goodbyedpi.exe`, `WinDivert.dll` ve `WinDivert64.sys` dosyalarını kendi içine gömen, harici bağımlılığı olmayan (~600 KB), tek dosyalık bir **GoodbyeDPI** arayüzü ve otomatik **Windows Servis Yöneticisi**dir.

## Özellikler

- **Tek Dosya (Single-File):** Tüm gerekli ikili dosyalar (`x86_64`) derleme sırasında `pdpi.exe` içine gömülür. Başka bir 64-bit Windows bilgisayara tek başına kopyalanıp çalıştırılabilir.
- **Sıfır Harici Crate:** Yalnızca Rust `std` ve native Win32 API'leri kullanır (`user32`, `gdi32`, `dwmapi`, `shell32`, `kernel32`).
- **Otomatik Windows Servisi (`GoodbyeDPI`):** Tek tıkla `C:\ProgramData\PDPI\bin\` altına dosyaları çıkarır, `GoodbyeDPI` servisini otomatik başlangıç (`auto`) olarak kurar ve başlatır.
- **Temiz Kaldırma:** `Servisi Kaldır` ile `GoodbyeDPI`, `WinDivert` ve `WinDivert14` servislerini durdurup temizler.
- **VS Code Dark+ Tarzı Türkçe Arayüz:** Profil seçimi, özel parametre düzenleme, konsol çıktısı ve alt durum çubuğunda aktif servis profili (`Servis: ÇALIŞIYOR [Türkiye DNS]`).
- **UAC Desteği:** Yönetici izni gerektiren işlemlerde tek tıkla yönetici olarak yeniden başlatma sunar.

## Hazır Profiller

| Profil | Açıklama |
| --- | --- |
| **Türkiye DNS** | `-5 --set-ttl 5 --dns-addr 77.88.8.8 --dns-port 1253 --dnsv6-addr 2a02:6b8::feed:0ff --dnsv6-port 1253` |
| **Superonline** | `--set-ttl 3` |
| **Agresif (-9)** | `-9 --dns-addr 77.88.8.8 --dns-port 1253 --dnsv6-addr 2a02:6b8::feed:0ff --dnsv6-port 1253` |
| **Dengeli (-5)** | `-5 --set-ttl 5` |
| **Özel Ayar** | Düzenlenebilir özel komut satırı parametreleri |

## Derleme

```powershell
cargo build --release --offline
```

Çıktı dosyası: `target\release\pdpi.exe`

## Lisans

Bu proje [MIT Lisansı](LICENSE) ile lisanslanmıştır — herkes ücretsiz olarak kullanabilir, değiştirebilir ve dağıtabilir.

> **Not:** Gömülü `goodbyedpi.exe` (ValdikSS/GoodbyeDPI) ve `WinDivert` sürücüleri kendi açık kaynak lisanslarına tabidir.

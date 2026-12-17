# Terra Shift v22.0 — Rust + Bevy 0.15 PBR + HDR Bloom + WASM

**Terra Shift v22.0** oyununun sıfırdan saf Rust ve **Bevy 0.15.3 ECS** 3D motoruyla yeniden inşa edilmiş PBR + HDR Bloom + WebGL2/WASM sürümüdür.

## Mimari & Görsel Yükseltmeler
- **HDR + ACES Filmic + Gerçek GPU Bloom (`src/world.rs`)**: `Camera { hdr: true }`, `Tonemapping::AcesFilmic`, `Bloom::NATURAL`, dinamik `DistanceFog`, güneş/gün batımı yönlü ışıklar ve güçlendirmeye göre renk değiştiren kahraman dinamik `PointLight` ışığı.
- **Prosedürel GPU PBR Dokuları (`src/textures.rs`)**: Harici PNG dosyası olmadan başlangıçta bellekte üretilen asfalt yol, ışıklı şehir gökdelen pencereleri ve siberpunk neon ızgara dokuları.
- **120 Hz Deterministik Fizik & ECS (`src/state.rs`, `src/player.rs`)**: `Time<Fixed>::from_hz(120.0)`, pause anında temizlenen 150 ms giriş tamponu, 3D eklemli kahraman hiyerarşisi (salınan bacak/kol, hoverboard, çift plazma egzozlu Jetpack, yarı saydam kalkan küresi) ve %4 kısa kenar mobil kaydırma.
- **v22.0 Oynanış Özellikleri (`src/obstacles.rs`)**: 0.2 sn HDR parlayan zemin tehlike şeritleri (kırmızı blocker / kehribar zıplama / cyan kayma / magenta yaklaşan tehdit), 540 m biyom döngüsü + son 45 m Portal Rift (+%12 hız/FOV), 6 güçlendirme (**Chronos** -%36 zaman yavaşlatma ve **Jetpack** 5.5 sn `y=5.6m` gökyüzü koşusu + 1.4 sn iniş dokunulmazlığı) ve 3.0x Perfect Dodge kombo.
- **Etkileşimli 3D Garaj & 6 PBR Kostüm (`src/ui.rs`)**: 360° dönen kamera ile 6 kostümü canlı önizleme, altınla açma ve kuşanma.
- **Saf Rust Prosedürel WAV Ses (`src/audio.rs`)**: Harici ses dosyası olmadan 16-bit PCM WAV sentezi (`AudioSource`).

## Yerel Çalıştırma (Masaüstü)

```bash
# 7 deterministik birim testini çalıştır
cargo test --lib

# Native 3D PBR + Bloom masaüstü sürümünü çalıştır
cargo run --release
```

## WebGL2 / WASM ile Telefonda Oynama (GitHub Pages)
1. Bu klasörü yeni bir GitHub reposuna (`main` dalına) yükle.
2. **Settings → Pages → Source: GitHub Actions** seçeneğini aç.
3. `.github/workflows/deploy-wasm.yml` otomatik olarak `cargo test --lib` koşar, `wasm32-unknown-unknown` sürümünü derler, `Cargo.lock` ile birebir uyumlu `wasm-bindgen-cli` sürümünü kurar ve canlı mobil WebGL2 linkini yayınlar.

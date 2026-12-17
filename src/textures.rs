use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource)]
pub struct ProceduralTextures {
    pub road_asphalt: Handle<Image>,
    pub city_windows: Handle<Image>,
    pub cyber_grid: Handle<Image>,
}

pub fn generate_procedural_textures(images: &mut Assets<Image>) -> ProceduralTextures {
    ProceduralTextures {
        road_asphalt: images.add(build_road_texture()),
        city_windows: images.add(build_city_windows_texture()),
        cyber_grid: images.add(build_cyber_grid_texture()),
    }
}

fn make_repeating_image(w: u32, h: u32, fill: [u8; 4]) -> Image {
    let mut img = Image::new_fill(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &fill,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    img
}

/// Crisp asphalt road texture with subtle grain, side curbs, and lane stripes.
fn build_road_texture() -> Image {
    let w = 128;
    let h = 128;
    let mut img = make_repeating_image(w, h, [28, 32, 42, 255]);

    for y in 0..h {
        for x in 0..w {
            let hash = ((x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)) >> 13) & 15;
            let grain = (hash as f32 - 7.5) * 0.004;
            let mut r = 0.12 + grain;
            let mut g = 0.14 + grain;
            let mut b = 0.18 + grain;

            // Outer curb strips
            if x < 5 || x >= w - 5 {
                let stripe = (y / 16) % 2 == 0;
                if stripe {
                    r = 0.78;
                    g = 0.82;
                    b = 0.90;
                } else {
                    r = 0.20;
                    g = 0.24;
                    b = 0.30;
                }
            }
            // Subtle 3-lane divider lines
            let div1 = (x as i32 - 42).abs() <= 1;
            let div2 = (x as i32 - 85).abs() <= 1;
            if (div1 || div2) && (y % 32) < 18 {
                r = 0.75;
                g = 0.86;
                b = 0.96;
            }
            let _ = img.set_color_at(x, y, Color::srgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0)));
        }
    }
    img
}

/// Lit skyscraper window facade texture for City sunset biome.
fn build_city_windows_texture() -> Image {
    let w = 128;
    let h = 128;
    let mut img = make_repeating_image(w, h, [34, 38, 52, 255]);

    for y in 0..h {
        for x in 0..w {
            let cell_x = x % 16;
            let cell_y = y % 16;
            let win_x = x / 16;
            let win_y = y / 16;
            let is_window = (3..=12).contains(&cell_x) && (4..=11).contains(&cell_y);

            let col = if is_window {
                let hval = (win_x.wrapping_mul(73) ^ win_y.wrapping_mul(151)) % 11;
                if hval < 4 {
                    Color::srgb(1.0, 0.82, 0.44) // warm golden sunset window
                } else if hval < 6 {
                    Color::srgb(0.45, 0.78, 0.96) // cool office glass
                } else {
                    Color::srgb(0.18, 0.20, 0.28) // unlit glass
                }
            } else {
                Color::srgb(0.13, 0.15, 0.21)
            };
            let _ = img.set_color_at(x, y, col);
        }
    }
    img
}

/// Cyberpunk glowing neon architectural grid texture.
fn build_cyber_grid_texture() -> Image {
    let w = 128;
    let h = 128;
    let mut img = make_repeating_image(w, h, [14, 10, 28, 255]);

    for y in 0..h {
        for x in 0..w {
            let gx = x % 16;
            let gy = y % 16;
            let col = if gx == 0 || gy == 0 {
                Color::srgb(0.16, 0.92, 1.0)
            } else if gx == 8 && gy == 8 {
                Color::srgb(1.0, 0.18, 0.72)
            } else {
                Color::srgb(0.07, 0.05, 0.16)
            };
            let _ = img.set_color_at(x, y, col);
        }
    }
    img
}

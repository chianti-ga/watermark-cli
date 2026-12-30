/*
 *     watermark-cli, a command-line tool for adding watermarks to images and PDFs
 *     Copyright (C) 2025-2026  Chianti GALLY
 *
 *     This program is free software: you can redistribute it and/or modify
 *     it under the terms of the GNU General Public License as published by
 *     the Free Software Foundation, either version 3 of the License, or
 *     (at your option) any later version.
 *
 *     This program is distributed in the hope that it will be useful,
 *     but WITHOUT ANY WARRANTY; without even the implied warranty of
 *     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *     GNU General Public License for more details.
 *
 *     You should have received a copy of the GNU General Public License
 *     along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use clap::Parser;
use imageproc::image::Rgba;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

const LONG_ABOUT: &str = "\
A command-line tool for adding watermarks to images with support for batch processing and various watermark patterns.
Designed to prevent identity theft and unauthorized copying of official documents through visible watermarking.


Copyright (C) 2025-2026 Chianti GALLY

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program.  If not, see <https://www.gnu.org/licenses/>.
";

#[derive(Parser, Debug)]
#[command(
    version,
    about = "A command-line tool for adding watermarks to images with support for batch processing and various watermark patterns.\nDesigned to prevent identity theft and unauthorized copying of official documents through visible watermarking.",
    long_about = LONG_ABOUT
)]
pub struct Cli {
    /// Input image file/directory
    #[arg(value_hint = clap::ValueHint::FilePath)]
    pub input_path: PathBuf,

    /// Watermark text
    pub watermark: String,

    /// JPEG quality 1–100
    #[arg(default_value_t = 90, short, long)]
    pub quality: u8,

    /// Vertical spacing between watermark
    #[arg(default_value = "1.5", short, long)]
    pub space_scale: f32,

    /// Watermark text scale
    #[arg(default_value = "0.05", short, long)]
    pub text_scale: f32,

    /// Watermark warp scale
    #[arg(default_value = "0.05", short, long)]
    pub warp_scale: f32,

    /// Watermark blur pixel width (ex: 5.0)
    #[arg(short, long, default_value = "0.0")]
    pub blur_sigma: f32,

    /// Recursively apply watermark to all images in the specified directory
    #[arg(short, long, action)]
    pub recursive: bool,

    /// Orientation of the watermark in degrees (-45° default)
    #[arg(short, long, default_value = "-45.0")]
    pub orientation: f32,

    /// Colors of the watermark, in RGBA format (128, 128, 128, 150 for exemple)
    #[arg(short = 'c', long, value_parser = parse_color, default_value = "128, 128, 128, 150")]
    pub color: Vec<Rgba<u8>>,
}

pub fn parse_color(s: &str) -> Result<Rgba<u8>, String> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != 4 {
        return Err(format!("Expected 4 color components, got {}", parts.len()));
    }

    let mut color: [u8; 4] = [0u8; 4];
    for (i, part) in parts.iter().enumerate() {
        match part.trim().parse::<u8>() {
            Ok(val) => color[i] = val,
            Err(_) => return Err(format!("Invalid color component: {}", part)),
        }
    }
    Ok(Rgba([color[0], color[1], color[2], color[3]]))
}

#[derive(Deserialize, Debug)]
struct Tag {
    name: String,
}
#[cfg(feature = "auto-update")]
pub fn check_update() {
    let config_file: PathBuf = std::env::home_dir()
        .unwrap_or_default()
        .join(".watermark-cli");
    if !config_file.exists() {
        println!("Would you like to enable automatic update checks? [Y/n]");
        let mut input: String = String::new();
        std::io::stdin().read_line(&mut input).unwrap_or_default();
        let enable_updates: bool = input.trim().to_lowercase() != "n";
        fs::write(&config_file, if enable_updates { "1" } else { "0" }).unwrap_or_default();
    }

    if fs::read_to_string(&config_file).unwrap_or_default().trim() == "1" {
        let current: &str = env!("CARGO_PKG_VERSION");

        match reqwest::blocking::Client::new()
            .get("https://api.github.com/repos/chianti-ga/watermark-cli/tags")
            .header(
                reqwest::header::USER_AGENT,
                format!("watermark-cli/{}", current),
            )
            .send()
            .and_then(|response| response.json::<Vec<Tag>>())
        {
            Ok(tags) => {
                if let Some(latest_tag) = tags.first() {
                    if latest_tag.name != format!("v{current}") {
                        println!(
                            "🎉 New version {} available! (Current version: v{})",
                            latest_tag.name, current
                        );
                    }
                }
            }
            Err(_) => println!("Unable to check for updates"),
        }
    }
}

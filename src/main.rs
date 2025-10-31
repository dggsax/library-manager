use clap::{Args, Parser, Subcommand, builder::{Styles, styling::AnsiColor}};
use std::path::PathBuf;
use id3::{Tag, TagLike};

fn styles() -> clap::builder::Styles {
    Styles::styled()
        .header(AnsiColor::Yellow.on_default())
        .usage(AnsiColor::Green.on_default())
        .literal(AnsiColor::Magenta.on_default())
        .placeholder(AnsiColor::Cyan.on_default())
        .valid(AnsiColor::Green.on_default())
}

#[derive(Parser)]
#[command(name = "mp3")]
#[command(about = "A CLI tool that sets MP3 genre tags to folder names")]
#[command(version)]
#[command(styles = styles())]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Prepare MP3 files by setting genre tags based on folder names
    Prepare(PrepareArgs),
    
    /// Convert a WAV file to MP3 format
    Convert(ConvertArgs),
    
    /// List metadata information from an MP3 file
    Info(InfoArgs),
}

#[derive(Debug, Args)]
pub struct PrepareArgs {
    /// Path to the directory containing folders with MP3 files
    #[arg(short, long)]
    directory: PathBuf,
}

#[derive(Debug, Args)]
pub struct ConvertArgs {
    /// Path to the input WAV file
    #[arg(short, long)]
    input: PathBuf,
    
    /// Bitrate for MP3 encoding (e.g., 128, 192, 320)
    #[arg(short, long, default_value = "320")]
    bitrate: u32,
}

#[derive(Debug, Args)]
pub struct InfoArgs {
    /// Path to the MP3 file to read metadata from
    #[arg(short, long)]
    file: PathBuf,
}

fn main() {
    let args = Cli::parse();
    
    match args.command {
        Command::Prepare(prepare_args) => {
            println!("Processing directory: {}", prepare_args.directory.display());
            
            // Check if the path exists and is a directory
            if !prepare_args.directory.exists() {
                eprintln!("Error: Directory '{}' does not exist", prepare_args.directory.display());
                std::process::exit(1);
            }
            
            if !prepare_args.directory.is_dir() {
                eprintln!("Error: '{}' is not a directory", prepare_args.directory.display());
                std::process::exit(1);
            }
            
            // Iterate through each subdirectory
            match std::fs::read_dir(&prepare_args.directory) {
                Ok(entries) => {
                    for entry in entries {
                        match entry {
                            Ok(entry) => {
                                let path = entry.path();
                                
                                // Only process directories
                                if path.is_dir() {
                                    let folder_name = path.file_name().unwrap_or_default().to_string_lossy();
                                    println!("Processing folder: {}", folder_name);
                                    
                                    // Process MP3 files in this directory
                                    process_mp3_files_in_directory(&path, &folder_name);
                                }
                            }
                            Err(e) => eprintln!("Error reading entry: {}", e),
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error reading directory: {}", e);
                    std::process::exit(1);
                }
            }
        }
        
        Command::Convert(convert_args) => {
            // Validate input file exists
            if !convert_args.input.exists() {
                eprintln!("Error: Input file '{}' does not exist", convert_args.input.display());
                std::process::exit(1);
            }
            
            // Validate input is a WAV file
            if let Some(ext) = convert_args.input.extension() {
                if ext.to_string_lossy().to_lowercase() != "wav" {
                    eprintln!("Warning: Input file does not have .wav extension");
                }
            }
            
            // Create output path in same folder with same name, just .mp3 extension
            let mut output_path = convert_args.input.clone();
            output_path.set_extension("mp3");
            
            println!("Converting '{}' to '{}'...", convert_args.input.display(), output_path.display());
            println!("Using bitrate: {}k", convert_args.bitrate);
            
            // Convert using ffmpeg
            match convert_wav_to_mp3(&convert_args.input, &output_path, convert_args.bitrate) {
                Ok(_) => println!("✓ Conversion successful!"),
                Err(e) => {
                    eprintln!("✗ Conversion failed: {}", e);
                    std::process::exit(1);
                }
            }
        }
        
        Command::Info(info_args) => {
            // Validate input file exists
            if !info_args.file.exists() {
                eprintln!("Error: File '{}' does not exist", info_args.file.display());
                std::process::exit(1);
            }
            
            // Display metadata
            match display_metadata(&info_args.file) {
                Ok(_) => {},
                Err(e) => {
                    eprintln!("✗ Failed to read metadata: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}

fn process_mp3_files_in_directory(dir_path: &PathBuf, folder_name: &str) {
    match std::fs::read_dir(dir_path) {
        Ok(entries) => {
            for entry in entries {
                match entry {
                    Ok(entry) => {
                        let file_path = entry.path();
                        
                        // Check if it's an MP3 file
                        if let Some(extension) = file_path.extension() {
                            if extension.to_string_lossy().to_lowercase() == "mp3" {
                                println!("  Processing MP3: {}", file_path.file_name().unwrap_or_default().to_string_lossy());
                                
                                // Update the genre tag
                                match update_mp3_genre(&file_path, folder_name) {
                                    Ok(_) => println!("    ✓ Updated genre to '{}'", folder_name),
                                    Err(e) => eprintln!("    ✗ Error updating genre: {}", e),
                                }
                            }
                        }
                    }
                    Err(e) => eprintln!("Error reading file: {}", e),
                }
            }
        }
        Err(e) => {
            eprintln!("Error reading directory {}: {}", dir_path.display(), e);
        }
    }
}

fn update_mp3_genre(file_path: &PathBuf, genre: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Read existing tag or create new one
    let mut tag = match Tag::read_from_path(file_path) {
        Ok(tag) => tag,
        Err(_) => Tag::new(),
    };
    
    // Set the genre
    tag.set_genre(genre);
    
    // Write the tag back to the file
    tag.write_to_path(file_path, id3::Version::Id3v24)?;
    
    Ok(())
}

fn convert_wav_to_mp3(input: &PathBuf, output: &PathBuf, bitrate: u32) -> Result<(), Box<dyn std::error::Error>> {
    // Check if ffmpeg is installed
    let ffmpeg_check = std::process::Command::new("ffmpeg")
        .arg("-version")
        .output();
    
    if ffmpeg_check.is_err() {
        return Err("ffmpeg is not installed or not found in PATH. Please install ffmpeg to use this feature.".into());
    }
    
    // Build the ffmpeg command
    let output_result = std::process::Command::new("ffmpeg")
        .arg("-i")
        .arg(input.as_os_str())
        .arg("-vn")  // No video
        .arg("-ar")
        .arg("44100")  // Audio sample rate
        .arg("-ac")
        .arg("2")  // Audio channels (stereo)
        .arg("-b:a")
        .arg(format!("{}k", bitrate))  // Bitrate
        .arg("-y")  // Overwrite output file if it exists
        .arg(output.as_os_str())
        .output()?;
    
    if !output_result.status.success() {
        let stderr = String::from_utf8_lossy(&output_result.stderr);
        return Err(format!("ffmpeg conversion failed: {}", stderr).into());
    }
    
    Ok(())
}

fn display_metadata(file_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Read the tag from the file
    let tag = Tag::read_from_path(file_path)?;
    
    println!("Metadata for: {}", file_path.display());
    println!("{}", "=".repeat(60));
    
    // Display common metadata fields
    if let Some(title) = tag.title() {
        println!("Title:       {}", title);
    }
    
    if let Some(artist) = tag.artist() {
        println!("Artist:      {}", artist);
    }
    
    if let Some(album) = tag.album() {
        println!("Album:       {}", album);
    }
    
    if let Some(album_artist) = tag.album_artist() {
        println!("Album Artist: {}", album_artist);
    }
    
    if let Some(genre) = tag.genre() {
        println!("Genre:       {}", genre);
    }
    
    if let Some(year) = tag.year() {
        println!("Year:        {}", year);
    }
    
    if let Some(track) = tag.track() {
        if let Some(total_tracks) = tag.total_tracks() {
            println!("Track:       {}/{}", track, total_tracks);
        } else {
            println!("Track:       {}", track);
        }
    }
    
    if let Some(disc) = tag.disc() {
        if let Some(total_discs) = tag.total_discs() {
            println!("Disc:        {}/{}", disc, total_discs);
        } else {
            println!("Disc:        {}", disc);
        }
    }
    
    if let Some(duration) = tag.duration() {
        let minutes = duration / 60;
        let seconds = duration % 60;
        println!("Duration:    {}:{:02}", minutes, seconds);
    }
    
    // Display picture information if available
    let pictures: Vec<_> = tag.pictures().collect();
    if !pictures.is_empty() {
        println!("Pictures:    {} embedded image(s)", pictures.len());
    }
    
    println!("{}", "=".repeat(60));
    
    Ok(())
}

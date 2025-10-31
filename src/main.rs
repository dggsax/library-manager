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
}

#[derive(Debug, Args)]
pub struct PrepareArgs {
    /// Path to the directory containing folders with MP3 files
    #[arg(short, long)]
    directory: PathBuf,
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

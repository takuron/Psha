use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::error::Error;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

// 声明我们新创建的 hash 模块
mod hash;
// 引入新模块中的函数和枚举
use hash::{generate_checksum_line, verify_checksum_line, VerificationStatus};

const CHECKSUM_FILE: &str = ".sha256";

/// A simple and portable tool to create and verify SHA256 checksums for a directory.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Create a new checksums file (.sha256). If not present, runs in verification mode.
    #[arg(short, long, default_value_t = false)]
    create: bool,
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    // Parse the command-line arguments provided by the user.
    let cli = Cli::parse();

    if cli.create {
        println!("Running in CREATE mode...");
        create_checksums_parallel()?;
    } else {
        println!("Running in VERIFY mode...");
        verify_checksums()?;
    }

    Ok(())
}

/// 使用 rayon 和 indicatif 并行创建校验文件
fn create_checksums_parallel() -> Result<(), Box<dyn Error + Send + Sync>> {
    println!("Scanning files...");
    // 步骤 1: 首先收集所有需要处理的文件路径
    let files_to_process: Vec<PathBuf> = WalkDir::new(".")
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let path = e.path();
            path.is_file() && path.file_name() != Some(CHECKSUM_FILE.as_ref())
        })
        .map(|e| e.path().to_path_buf())
        .collect();

    let file_count = files_to_process.len() as u64;
    if file_count == 0 {
        println!(
            "No files to process. An empty '{}' will be created.",
            CHECKSUM_FILE
        );
    } else {
        println!("Found {} files to process. Starting hashing...", file_count);
    }

    // 步骤 2: 设置进度条
    let pb = ProgressBar::new(file_count);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")?
        .progress_chars("#>-"));

    // 步骤 3: 使用 rayon 的并行迭代器处理文件
    let results: Vec<_> = files_to_process
        .par_iter()
        .map(|path| {
            let line_result = generate_checksum_line(path);
            pb.inc(1); // 每处理完一个文件，进度条就增加1
            line_result
        })
        .collect();

    pb.finish_with_message("Hashing complete.");

    // 步骤 4: 将所有结果一次性写入文件
    println!("Writing results to '{}'...", CHECKSUM_FILE);
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(CHECKSUM_FILE)?;

    let mut writer = BufWriter::new(file);

    for result in results {
        match result {
            Ok(line) => writeln!(writer, "{}", line)?,
            Err(e) => eprintln!("Warning: {}", e),
        }
    }
    writer.flush()?; // 确保所有缓冲的数据都被写入文件
    println!("Checksum file created successfully.");
    Ok(())
}

/// 使用 hash 模块的函数来校验文件
fn verify_checksums() -> Result<(), Box<dyn Error + Send + Sync>> {
    let path = Path::new(CHECKSUM_FILE);
    if !path.exists() {
        eprintln!("Error: Checksum file '{}' not found.", CHECKSUM_FILE);
        eprintln!("Hint: Run with '-c' or '--create' to generate it first.");
        return Ok(()); // 正常退出，因为这不是一个致命错误
    }

    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut ok_count = 0;
    let mut failed_count = 0;
    let mut missing_count = 0;
    let mut invalid_lines = 0;

    for line in reader.lines() {
        if let Ok(line_content) = line {
            // 忽略空行
            if line_content.trim().is_empty() {
                continue;
            }

            match verify_checksum_line(&line_content) {
                VerificationStatus::Ok(p) => {
                    println!("{}: OK", p.display());
                    ok_count += 1;
                }
                VerificationStatus::Failed(p) => {
                    println!("{}: FAILED", p.display());
                    failed_count += 1;
                }
                VerificationStatus::Missing(p) => {
                    println!("{}: MISSING", p.display());
                    missing_count += 1;
                }
                VerificationStatus::InvalidFormat => {
                    eprintln!("Skipping invalid line: {}", line_content);
                    invalid_lines += 1;
                }
            }
        }
    }

    println!("\nVerification summary:");
    println!("  OK: {}", ok_count);
    println!("  FAILED: {}", failed_count);
    println!("  MISSING: {}", missing_count);
    if invalid_lines > 0 {
        println!("  (Skipped {} invalid lines)", invalid_lines);
    }

    if failed_count > 0 || missing_count > 0 {
        println!("\nVerification finished with errors.");
    } else {
        println!("\nVerification successful. All files match.");
    }

    // 新增：暂停程序，等待用户按 Enter 键
    println!("\nPress Enter to exit...");
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer)?;

    Ok(())
}

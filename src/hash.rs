use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};
use sha2::{Digest, Sha256};
use hex;

/// 定义校验结果的枚举，使代码更清晰
#[derive(Debug, PartialEq)]
pub enum VerificationStatus {
    Ok(PathBuf),
    Failed(PathBuf),
    Missing(PathBuf),
    InvalidFormat,
}

/// 计算单个文件的 SHA256 哈希值
/// 返回十六进制字符串形式的哈希
fn calculate_sha256(path: &Path) -> Result<String, io::Error> {
    let input = File::open(path)?;
    let mut reader = BufReader::new(input);
    let mut hasher = Sha256::new();
    let mut buffer = [0; 8192]; // 8KB buffer

    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }

    let hash = hasher.finalize();
    Ok(hex::encode(hash))
}

/// 根据输入的路径生成一行符合 sha256sum 格式的校验结果
/// [修改] 确保路径分隔符统一为 '/'
pub fn generate_checksum_line(file_path: &Path) -> Result<String, Box<dyn Error + Send + Sync>> {
    let hash = calculate_sha256(file_path)
        .map_err(|e| format!("Failed to read or hash file '{}': {}", file_path.display(), e))?;

    // 将路径转换为字符串，并将所有反斜杠 '\' 替换为正斜杠 '/'
    // 这确保了无论在哪个操作系统上，输出格式都是一致的。
    let normalized_path = file_path.to_string_lossy().replace('\\', "/");

    Ok(format!("{}  {}", hash, normalized_path))
}

/// 校验单行结果
pub fn verify_checksum_line(line: &str) -> VerificationStatus {
    let parts: Vec<&str> = line.splitn(2, "  ").collect();
    if parts.len() != 2 || parts[0].len() != 64 {
        return VerificationStatus::InvalidFormat;
    }

    let expected_hash = parts[0];
    let path_str = parts[1];
    let file_path = PathBuf::from(path_str);

    if file_path.exists() {
        if let Ok(actual_hash) = calculate_sha256(&file_path) {
            if actual_hash == expected_hash {
                VerificationStatus::Ok(file_path)
            } else {
                VerificationStatus::Failed(file_path)
            }
        } else {
            // 文件存在但无法读取或计算哈希
            VerificationStatus::Failed(file_path)
        }
    } else {
        VerificationStatus::Missing(file_path)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use tempfile::tempdir;

    /// 辅助函数：创建测试文件
    fn create_test_file(path: &Path, content: &str) {
        let mut file = File::create(path).unwrap();
        writeln!(file, "{}", content).unwrap();
    }

    #[test]
    fn test_calculate_sha256_known_value() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        create_test_file(&file_path, "hello world");

        // "hello world" 的 SHA256 哈希值
        let expected_hash = "a948904f2f0f479b8f8197694b30184b0d2ed1c1cd2a1ec0fb85d299a192a447";
        assert_eq!(calculate_sha256(&file_path).unwrap(), expected_hash);
    }

    #[test]
    fn test_generate_checksum_line_format() {
        // Setup a temporary directory with a subdirectory
        let dir = tempdir().unwrap();
        let subdir = dir.path().join("subdir");
        fs::create_dir(&subdir).unwrap();

        // Create a test file inside the subdirectory. The path will have OS-specific separators on Windows.
        let file_to_hash = subdir.join("test.txt");
        create_test_file(&file_to_hash, "hello");

        // Call the function with the real, existing file path.
        let line = generate_checksum_line(&file_to_hash).unwrap();

        // Check that the output path has been normalized to use forward slashes.
        // We construct the expected path fragment from the path we used.
        let expected_path_in_line = file_to_hash.to_string_lossy().replace('\\', "/");

        assert!(line.contains(&expected_path_in_line));
        // Also a simple check to ensure no backslashes are present in the final output string.
        assert!(!line.contains('\\'));
    }

    #[test]
    fn test_verify_ok() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        create_test_file(&file_path, "all good");
        let hash = calculate_sha256(&file_path).unwrap();
        let line = format!("{}  {}", hash, file_path.display());

        assert_eq!(verify_checksum_line(&line), VerificationStatus::Ok(file_path));
    }

    #[test]
    fn test_verify_failed() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        create_test_file(&file_path, "original");
        let hash = calculate_sha256(&file_path).unwrap();

        // 修改文件内容
        create_test_file(&file_path, "modified");

        let line = format!("{}  {}", hash, file_path.display());
        assert_eq!(verify_checksum_line(&line), VerificationStatus::Failed(file_path));
    }

    #[test]
    fn test_verify_missing() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("non_existent.txt");
        let dummy_hash = "f2ca1bb6c7e907d06dafe4687e579fce76b37e4e93b7605022da52e6ccc26fd2";
        let line = format!("{}  {}", dummy_hash, file_path.display());

        assert_eq!(verify_checksum_line(&line), VerificationStatus::Missing(file_path));
    }

    #[test]
    fn test_verify_invalid_format() {
        let line1 = "invalid line";
        let line2 = "short_hash  file.txt";
        let line3 = "f2ca1bb6c7e907d06dafe4687e579fce76b37e4e93b7605022da52e6ccc26fd2";

        assert_eq!(verify_checksum_line(line1), VerificationStatus::InvalidFormat);
        assert_eq!(verify_checksum_line(line2), VerificationStatus::InvalidFormat);
        assert_eq!(verify_checksum_line(line3), VerificationStatus::InvalidFormat);
    }
}

use predicates::prelude::*; // 用于编写断言
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use assert_cmd::Command;
use tempfile::tempdir;     // 用于创建临时目录

/// 辅助函数：在指定路径创建并写入内容
fn create_test_file(path: &Path, content: &str) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    writeln!(file, "{}", content)?;
    Ok(())
}

#[test]
fn test_end_to_end_workflow() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 【准备】 创建一个临时目录用于测试，避免污染实际文件系统
    let dir = tempdir()?;
    let dir_path = dir.path();

    // 在临时目录中创建子目录和测试文件
    fs::create_dir(dir_path.join("subdir"))?;
    create_test_file(&dir_path.join("file1.txt"), "hello")?;
    create_test_file(&dir_path.join("file2.txt"), "world")?;
    create_test_file(&dir_path.join("subdir/file3.txt"), "rust")?;

    // 2. 【测试创建功能】
    let mut cmd_create = Command::cargo_bin("psha")?;
    cmd_create.arg("-c").current_dir(&dir_path); // 在临时目录中运行

    // 断言：命令成功执行，并且输出包含成功信息
    cmd_create
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Checksum file created successfully.",
        ));

    // 断言：.sha256 文件确实被创建了
    let checksum_file_path = dir_path.join(".sha256");
    assert!(checksum_file_path.exists());

    // 断言：文件内容包含了我们创建的三个文件的记录
    let content = fs::read_to_string(&checksum_file_path)?;
    assert!(content.contains("file1.txt"));
    assert!(content.contains("file2.txt"));
    assert!(content.contains("subdir/file3.txt"));

    // 3. 【测试校验功能 - 全部成功】
    let mut cmd_verify_ok = Command::cargo_bin("psha")?;
    cmd_verify_ok.current_dir(&dir_path);
    // [修改] 写入一个换行符到标准输入，模拟用户按 Enter 键
    cmd_verify_ok.write_stdin("\n");

    // 断言：所有文件都显示 OK，并且有最终的成功摘要
    cmd_verify_ok
        .assert()
        .success()
        .stdout(predicate::str::contains("file1.txt: OK"))
        .stdout(predicate::str::contains("file2.txt: OK"))
        .stdout(predicate::str::contains("subdir/file3.txt: OK"))
        .stdout(predicate::str::contains("Verification successful."));

    // 4. 【测试校验功能 - 文件被修改】
    create_test_file(&dir_path.join("file1.txt"), "modified content")?; // 修改文件内容

    let mut cmd_verify_fail = Command::cargo_bin("psha")?;
    cmd_verify_fail.current_dir(&dir_path);
    // [修改] 写入一个换行符到标准输入
    cmd_verify_fail.write_stdin("\n");

    // 断言：被修改的文件显示 FAILED，并且有最终的错误摘要
    cmd_verify_fail
        .assert()
        .success()
        .stdout(predicate::str::contains("file1.txt: FAILED"))
        .stdout(predicate::str::contains("Verification finished with errors."));

    // 5. 【测试校验功能 - 文件丢失】
    fs::remove_file(&dir_path.join("file2.txt"))?; // 删除一个文件

    let mut cmd_verify_missing = Command::cargo_bin("psha")?;
    cmd_verify_missing.current_dir(&dir_path);
    // [修改] 写入一个换行符到标准输入
    cmd_verify_missing.write_stdin("\n");

    // 断言：丢失的文件显示 MISSING，并且有最终的错误摘要
    cmd_verify_missing
        .assert()
        .success()
        .stdout(predicate::str::contains("file2.txt: MISSING"))
        .stdout(predicate::str::contains("Verification finished with errors."));

    // 当 `dir` 变量离开作用域时，tempfile 库会自动清理临时目录
    Ok(())
}

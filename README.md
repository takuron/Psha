# psha 🦀

[English](#english) | [中文](#中文)

---

## <a name="english">English</a>

### `psha`: A Simple and Fast SHA256 Checksum Tool

`psha` is a simple, fast, and portable command-line tool written in Rust for creating and verifying SHA256 checksums. It recursively scans a directory, calculates the hash for each file, and saves the results in a format compatible with `sha256sum`.

### Features

-   **Fast & Parallel**: Utilizes all available CPU cores for multi-threaded hashing, complete with a progress bar for large directories.
-   **Cross-Platform**: Generates a standardized checksum file using forward slashes (`/`) as path separators, ensuring compatibility between Windows, macOS, and Linux.
-   **Simple API**: A minimal and intuitive command-line interface.
-   **Detailed Verification**: Provides a clear summary of verified (`OK`), modified (`FAILED`), and missing (`MISSING`) files.

### Installation

1.  Ensure you have the [Rust toolchain](https://www.rust-lang.org/tools/install) installed.
2.  Clone this repository:
    ```bash
    git clone https://your-repository-url/psha.git
    cd psha
    ```
3.  Build the project in release mode:
    ```bash
    cargo build --release
    ```
4.  The executable will be located at `target/release/psha`. You can copy it to a directory in your system's `PATH` (e.g., `/usr/local/bin` or `C:\Windows\System32`) to use it anywhere.

### Usage

#### Creating a Checksum File

Navigate to the directory you want to scan and run:
```bash
psha --create
```

Or the short version:
```bash
psha -c
```

This will create a hidden file named `.sha256` in the current directory, containing the checksums for all files.

#### Verifying Files

To verify the integrity of the files, simply run `psha` in the same directory:
```bash
psha
```

The tool will read the `.sha256` file, re-calculate the hash for each file, and report any discrepancies. After the check, it will wait for you to press Enter before exiting.

### License

This project is licensed under the Apache License 2.0 .

## <a name="中文">中文</a>

## psha: 一款简单、快速的 SHA256 校验工具

psha 是一个使用 Rust 编写的简单、快速且便携的命令行工具，用于创建和验证文件的 SHA256 校验和。它会递归地扫描一个目录，为每个文件计算哈希值，并以兼容 `sha256sum` 的格式保存结果。

### 功能特性

-   **快速并行**: 利用所有可用的 CPU 核心进行多线程哈希计算，并为大型目录提供进度条。
-   **跨平台兼容**: 始终使用正斜杠 (`/`) 作为路径分隔符来生成标准化的校验文件，确保在 Windows、macOS 和 Linux 之间完全兼容。
-   **简洁的接口**: 极简且直观的命令行操作。
-   **详细的校验报告**: 提供清晰的校验摘要，报告已验证 (`OK`)、被修改 (`FAILED`) 和已丢失 (`MISSING`) 的文件。

### 安装

1.  确保您已经安装了 [Rust 工具链](https://www.rust-lang.org/tools/install)。
2.  克隆本仓库：
    ```bash
    git clone https://your-repository-url/psha.git
    cd psha
    ```
3.  以 release 模式构建项目：
    ```bash
    cargo build --release
    ```
4.  可执行文件将位于 `target/release/psha`。您可以将其复制到系统 `PATH` 路径下的目录中（例如 `/usr/local/bin` 或 `C:\Windows\System32`），以便在任何地方使用。

### 使用方法

#### 创建校验文件

进入您想要扫描的目录，然后运行：
```bash
psha --create
```

或者使用短命令：
```bash
psha -c
```

这将在当前目录下创建一个名为 `.sha256` 的隐藏文件，其中包含了所有文件的校验和。

#### 校验文件

要验证文件的完整性，只需在同一目录下运行 `psha`：
```bash
psha
```

工具会读取 `.sha256` 文件，重新计算每个文件的哈希值，并报告任何不一致的情况。检查完成后，程序会等待您按 Enter 键再退出。

### 许可证

本项目采用 Apache License 2.0 。
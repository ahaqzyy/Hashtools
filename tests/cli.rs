//! 集成测试：以真实进程方式验证命令行行为。

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// 由 cargo 注入的被测可执行文件路径。
const BIN: &str = env!("CARGO_BIN_EXE_HashTools");

const SHA256_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const MD5_ABC: &str = "900150983cd24fb0d6963f7d28e17f72";
const SM3_ABC: &str = "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0";

/// 运行被测程序，可选地向标准输入写入数据。
fn run(args: &[&str], stdin: Option<&[u8]>) -> Output {
    let mut command = Command::new(BIN);
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });

    let mut child = command.spawn().expect("启动被测程序失败");

    if let Some(data) = stdin {
        child
            .stdin
            .as_mut()
            .expect("标准输入管道缺失")
            .write_all(data)
            .expect("写入标准输入失败");
    }

    child.wait_with_output().expect("等待子进程失败")
}

/// 生成一个临时文件，返回路径；调用方负责删除。
fn temp_file(name: &str, content: &[u8]) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("系统时间异常")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("hashtools-{nanos}-{name}"));
    fs::write(&path, content).expect("写入临时文件失败");
    path
}

#[test]
fn list_shows_all_algorithms() {
    let output = run(&["list"], None);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    for name in [
        "md5", "sha1", "sha224", "sha256", "sha384", "sha512", "sm3", "blake3",
    ] {
        assert!(
            stdout.contains(name),
            "缺少算法 {name}，实际输出:\n{stdout}"
        );
    }
    assert!(stdout.contains("国密"), "sm3 应标注为国密算法:\n{stdout}");
}

#[test]
fn hashes_stdin_with_sm3() {
    let output = run(&["hash", "-a", "sm3"], Some(b"abc"));
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains(SM3_ABC), "实际输出:\n{stdout}");
}

#[test]
fn verify_infers_algorithm_from_hash_length() {
    let path = temp_file("sm3.txt", b"abc");
    let path_arg = path.to_string_lossy().to_string();

    // 32 字节长度会优先推断为 sha256，因此 sm3 必须显式指定算法。
    let inferred = run(&["verify", &path_arg, SM3_ABC], None);
    assert_eq!(inferred.status.code(), Some(1));

    let explicit = run(&["verify", "-a", "sm3", &path_arg, SM3_ABC], None);
    assert!(explicit.status.success());

    fs::remove_file(&path).ok();
}

#[test]
fn hashes_stdin_with_default_algorithm() {
    let output = run(&["hash"], Some(b"abc"));
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains(SHA256_ABC), "实际输出:\n{stdout}");
}

#[test]
fn hashes_multiple_algorithms_in_one_pass() {
    let output = run(&["hash", "-a", "md5,sha256", "-"], Some(b"abc"));
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains(MD5_ABC), "实际输出:\n{stdout}");
    assert!(stdout.contains(SHA256_ABC), "实际输出:\n{stdout}");
    assert!(stdout.contains("md5") && stdout.contains("sha256"));
}

#[test]
fn hashes_file_and_verify_succeeds() {
    let path = temp_file("abc.txt", b"abc");
    let path_arg = path.to_string_lossy().to_string();

    let hashed = run(&["hash", "-a", "sha256", &path_arg], None);
    let stdout = String::from_utf8_lossy(&hashed.stdout).to_string();
    assert!(hashed.status.success());
    assert!(stdout.contains(SHA256_ABC));

    let verified = run(&["verify", &path_arg, SHA256_ABC], None);
    let verify_out = String::from_utf8_lossy(&verified.stdout);
    assert!(
        verified.status.success(),
        "校验应通过，实际输出:\n{verify_out}"
    );
    assert!(verify_out.starts_with("OK"));

    fs::remove_file(&path).ok();
}

#[test]
fn verify_fails_on_mismatch_with_exit_code_one() {
    let path = temp_file("mismatch.txt", b"abc");
    let path_arg = path.to_string_lossy().to_string();
    let wrong = "0".repeat(64);

    let output = run(&["verify", &path_arg, &wrong], None);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert_eq!(output.status.code(), Some(1));
    assert!(stdout.starts_with("FAILED"), "实际输出:\n{stdout}");

    fs::remove_file(&path).ok();
}

#[test]
fn unknown_algorithm_is_rejected() {
    let output = run(&["hash", "-a", "sha3"], Some(b"abc"));
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success());
    assert!(
        stderr.to_lowercase().contains("sha3"),
        "错误提示应提到非法算法，实际输出:\n{stderr}"
    );
}

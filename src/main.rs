use blend::Blend;
use clap::{Parser, ValueHint};
use libflate::gzip::Decoder;
use regex::Regex;
use std::{
    error::Error,
    ffi::OsStr,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Parser, Debug)]
#[command(version, about="Blender file diff", long_about = None)]
pub struct Args {
    /// Show memory addresses (results in noisy diff)
    #[arg(short, long, default_value_t = false)]
    show_address: bool,
    /// Tool to use for diffs
    #[arg(short, long, default_value = "opendiff")]
    difftool: String,
    /// Blender .blend file
    #[arg(value_hint = ValueHint::FilePath)]
    blend1: PathBuf,
    /// Blender .blend file
    #[arg(value_hint = ValueHint::FilePath)]
    blend2: PathBuf,
}

fn dump_blend(
    blend_path: impl Into<PathBuf>,
    show_address: bool,
) -> Result<String, Box<dyn Error>> {
    let mut file = File::open(blend_path.into())?;
    let mut data = Vec::new();
    file.read_to_end(&mut data)?;

    if data[0..7] != *b"BLENDER" {
        let mut decoder = Decoder::new(&data[..])?;
        let mut gzip_data = Vec::new();
        decoder.read_to_end(&mut gzip_data)?;

        data = gzip_data;
    }

    let blend = Blend::new(&data[..]).expect("error loading blend file");
    drop(data);
    let mut buffer = Vec::new();
    for o in blend.root_instances() {
        write!(buffer, "{}", o)?;
    }
    writeln!(buffer)?;
    let dumpstr = str::from_utf8(&buffer)?;

    if show_address {
        Ok(dumpstr.into())
    } else {
        let re = Regex::new(r"@[0-9]+").unwrap();
        Ok(re.replace_all(dumpstr, "<address>").into())
    }
}

fn output_path(
    dir: &Path,
    source: &Path,
    extra: impl AsRef<OsStr>,
) -> Result<PathBuf, Box<dyn Error>> {
    let mut path = source.file_name().ok_or("invalid filename")?.to_os_string();
    path.push(extra.as_ref());
    Ok(dir.join(path))
}

pub fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let blendump1 = dump_blend(&args.blend1, args.show_address)?;
    let blendump2 = dump_blend(&args.blend2, args.show_address)?;

    let tmp_dir = tempfile::tempdir()?;
    let blendump1_path = output_path(tmp_dir.path(), &args.blend1, "1")?;
    fs::write(&blendump1_path, &blendump1)?;
    let blendump2_path = output_path(tmp_dir.path(), &args.blend2, "2")?;
    fs::write(&blendump2_path, &blendump2)?;

    let exit_status = Command::new(&args.difftool)
        .arg(blendump1_path)
        .arg(blendump2_path)
        .spawn()?
        .wait()?;
    if !exit_status.success() {
        return Err(format!(
            "{} failed: {}",
            args.difftool,
            exit_status.code().unwrap_or(-999),
        )
        .into());
    }
    Ok(())
}

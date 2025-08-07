use anyhow::{bail, Result};
use std::env::args;
use std::fs;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

const MAGIC_STRING: &[u8] = "\0asm".as_bytes();

fn main() -> Result<()> {
    let help = "Strips all custom sections from WASM file in place. \n\nUsage: wasm-strip <file>";
    let file = match args().nth(1) {
        None => {
            println!("{}", help);
            return Ok(());
        }
        Some(file) => {
            if file == "--help" || file == "-h" {
                println!("{}", help);
                return Ok(());
            } else {
                PathBuf::from(file)
            }
        }
    };
    if !file.is_file() {
        bail!("{:?} is not a file", file);
    }

    let tmp = file.with_extension("tmp");
    match strip(file, &tmp) {
        Ok(_) => Ok(()),
        Err(e) => {
            if tmp.exists() {
                let _ = fs::remove_file(&tmp);
            }
            Err(e)
        }
    }
}

fn strip(input: PathBuf, tmp: &PathBuf) -> Result<()> {
    let mut file = BufReader::new(File::open(&input)?);
    let mut buf = [0u8; 4];
    file.read_exact(&mut buf)?;
    if &buf != MAGIC_STRING {
        bail!("Not a WASM file");
    }
    let mut out_file = BufWriter::new(File::create(&tmp)?);
    out_file.write_all(MAGIC_STRING)?;
    file.read_exact(&mut buf)?;
    out_file.write_all(&buf)?;
    loop {
        let mut buf = [0u8; 1];
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        let id = buf[0];
        let mut length = leb128::read::unsigned(&mut file)?;
        if id == 0 {
            file.seek_relative(length as i64)?;
        } else {
            out_file.write_all(&buf)?;
            leb128::write::unsigned(&mut out_file, length)?;
            while length > 0 {
                let mut buf = [0u8; 1024];
                let len = std::cmp::min(length as usize, buf.len());
                let read = file.read(&mut buf[..len])?;
                if read == 0 {
                    return Err(anyhow::anyhow!("Unexpected EOF"));
                }
                out_file.write_all(&buf[..read])?;
                length -= read as u64;
            }
        }
    }

    fs::rename(&tmp, &input)?;

    Ok(())
}

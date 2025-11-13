use std::fmt::{Display, Formatter, Write};
use std::{env, io::Read};

const DEFAULT_BUFFER_SIZE: usize = 512;
const MAX_BYTES_DISPLAY_LINE: usize = 32;

fn main() {
    let mut args = env::args().skip(1);
    println!("args is: {:?}", args);

    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(false)
        .create(false)
        .open(&args.next().expect("no argument"))
        .expect("open error");

    HexDisplay::from(file, DEFAULT_BUFFER_SIZE)
        .run()
        .expect("RUNTIME ERROR");
}

#[derive(Debug, Default, Copy, Clone)]
struct Format {
    size: BytesSize,
    order: ByteOrder,
    lowercase: bool,
    disable_ascii_view: bool,
}
#[derive(Debug, Default, Copy, Clone)]
enum BytesSize {
    #[default]
    U8 = 1,
    U16 = 2,
    U32 = 4,
    U64 = 8,
}

impl BytesSize {
    fn inc(self) -> BytesSize {
        match self {
            BytesSize::U8 => BytesSize::U16,
            BytesSize::U16 => BytesSize::U32,
            BytesSize::U32 => BytesSize::U64,
            BytesSize::U64 => BytesSize::U64,
        }
    }
    fn dec(self) -> BytesSize {
        match self {
            BytesSize::U8 => BytesSize::U8,
            BytesSize::U16 => BytesSize::U8,
            BytesSize::U32 => BytesSize::U16,
            BytesSize::U64 => BytesSize::U32,
        }
    }
}

#[derive(Debug, Default, Copy, Clone)]
enum ByteOrder {
    #[default]
    LittleEndian,
    BigEndian,
}
struct HexDisplay<T> {
    src: T,
    curr_buf: Vec<u8>,
    fmt: Format,
    cnt: usize,
}

impl<T: Read> HexDisplay<T> {
    fn from(src: T, buf_size: usize) -> HexDisplay<T> {
        HexDisplay {
            src,
            curr_buf: vec![0; buf_size],
            fmt: Format::default(),
            cnt: 0,
        }
    }

    fn display(&self, n: usize) {
        // print the header
        let header_length = MAX_BYTES_DISPLAY_LINE * 3 - self.fmt.size as usize;
        let spacing = self.fmt.size as usize * 3 - 2;

        for i in 0..(MAX_BYTES_DISPLAY_LINE / self.fmt.size as usize) {
            print!("{:02}{}", i * self.fmt.size as usize, " ".repeat(spacing));
        }
        println!();
        println!("{}", "=".repeat(header_length));

        let bytes = &self.curr_buf[..n];
        let print = |c| {
            if self.fmt.lowercase {
                print!("{:02x}", c);
            } else {
                print!("{:02X}", c);
            }
        };
        for batch in bytes.chunks(MAX_BYTES_DISPLAY_LINE) {
            // print the hex
            for chunk in batch.chunks(self.fmt.size as usize) {
                match self.fmt.order {
                    ByteOrder::BigEndian => {
                        chunk.iter().for_each(print);
                    }
                    ByteOrder::LittleEndian => {
                        chunk.iter().rev().for_each(print);
                    }
                }
                print!("{}", " ".repeat(self.fmt.size as usize));
            }

            if !self.fmt.disable_ascii_view {
                // print the white space
                print!("{}\t|", "   ".repeat(MAX_BYTES_DISPLAY_LINE - batch.len()));

                // print the ascii
                batch
                    .iter()
                    .map(|v| Escape::from(*v))
                    .for_each(|c| print!("{}", c));
            }

            // flush
            println!();
        }
        println!();
        println!("{}", "-".repeat(header_length));
    }

    fn read(&mut self) -> Result<usize, ()> {
        let n = self.src.read(&mut self.curr_buf[..]).map_err(|e| {
            println!("{:?}", e);
        })?;
        println!("read in {n} bytes");
        println!("Address: {:016x}", self.cnt);
        self.cnt += n;
        Ok(n)
    }

    fn run(&mut self) -> Result<(), ()> {
        let mut n = self.read()?;
        let mut cmd = String::new();
        loop {
            self.display(n);
            cmd.clear();
            std::io::stdin()
                .read_line(&mut cmd)
                .expect("read cmd error");

            match cmd.trim() {
                "+" | "=" => self.fmt.size = self.fmt.size.inc(),
                "-" | "_" => self.fmt.size = self.fmt.size.dec(),
                "x" | "X" => self.fmt.lowercase = !self.fmt.lowercase,
                "<" | "," => self.fmt.order = ByteOrder::LittleEndian,
                ">" | "." => self.fmt.order = ByteOrder::BigEndian,
                "v" | "V" => self.fmt.disable_ascii_view = !self.fmt.disable_ascii_view,
                "quit" | "q" => break,
                "next" | _ => n = self.read()?,
            }
        }
        Ok(())
    }
}

struct Escape {
    c: u8,
}

impl Escape {
    fn from(c: u8) -> Escape {
        Escape { c }
    }
}

impl Display for Escape {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if !self.c.is_ascii_control() {
            f.write_char(char::from(self.c))?;
        }
        Ok(())
    }
}

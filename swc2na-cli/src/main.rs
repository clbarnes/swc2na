use parquet::file::metadata::KeyValue;
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    str::FromStr,
};
use swc2na::{AnyStructure, Builder, SortType, Unit, arrow::record_batch::RecordBatch};

use clap::Parser;

#[derive(Debug, Clone, Copy)]
enum OutputFormat {
    Ipc,
    Parquet,
    // TODO: hive partition parquet by fragment_id
}

impl FromStr for OutputFormat {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ipc" | "feather" => Ok(OutputFormat::Ipc),
            "parquet" => Ok(OutputFormat::Parquet),
            _ => anyhow::bail!("Invalid output format: {}", s),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Compression {
    Zstd,
    Lz4,
}

impl FromStr for Compression {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "zstd" => Ok(Compression::Zstd),
            "lz4" => Ok(Compression::Lz4),
            _ => anyhow::bail!("Invalid compression format: {}", s),
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    #[arg(
        short = 'o',
        long,
        help = "Output format: ipc or parquet (default inferred from output file extension)"
    )]
    output_format: Option<OutputFormat>,
    #[arg(short = 'c', long, help = "Context string (default new UUID v4)")]
    context: Option<String>,
    #[arg(
        short = 'u',
        long,
        help = "Unit of measurement for coordinates and radius as a full name (default 'micrometer')"
    )]
    unit: Option<Unit>,
    #[arg(
        short = 'a',
        long,
        help = "Additional attribute to include in `key=value` format; can be given multiple times"
    )]
    attribute: Vec<String>,
    #[arg(help = "Output file path")]
    output: PathBuf,
    #[arg(help = "Input file paths")]
    input: Vec<PathBuf>,
    #[arg(short = 'z', long, help = "Compression for output file: zstd or lz4")]
    compression: Option<Compression>,
}

fn read_swcs(args: &Cli) -> anyhow::Result<RecordBatch> {
    // TODO: split record batches?
    let context = args
        .context
        .clone()
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    // TODO: configurable sorting/ reindexing
    let mut builder = Builder::<AnyStructure>::new(
        context,
        args.unit.unwrap_or_default(),
        true,
        Some(SortType::DepthFirst),
    );
    let mut frag_id = 1;
    for path in &args.input {
        log::info!("Reading SWC file: {}", path.display());
        let f = BufReader::new(File::open(path).expect("failed to open file"));
        builder.read_swc(frag_id, f)?;
        frag_id += 1;
    }
    let mut rb = builder.finish();
    let meta = rb.schema_metadata_mut();

    for attr in &args.attribute {
        if let Some((k, v)) = attr.split_once('=') {
            let k = k.trim();
            let v = v.trim();
            if !k.is_empty() {
                meta.insert(format!("attr:{k}"), v.to_string());
            }
        }
    }

    Ok(rb)
}

fn add_metadata(rb: &mut RecordBatch, args: &Cli) {
    let meta = rb.schema_metadata_mut();

    for attr in &args.attribute {
        if let Some((k, v)) = attr.split_once('=') {
            let k = k.trim();
            let v = v.trim();
            if !k.is_empty() {
                meta.insert(format!("attr:{k}"), v.to_string());
            } else {
                log::warn!("Ignoring malformed attribute '{}'", attr);
            }
        } else {
            log::warn!("Ignoring malformed attribute '{}'", attr);
        }
    }
}

fn write_ipc(rb: RecordBatch, args: &Cli) -> anyhow::Result<()> {
    let file = File::create(&args.output)?;
    let mut b = arrow::ipc::writer::IpcWriteOptions::default();
    match args.compression {
        Some(Compression::Zstd) => {
            b = b.try_with_compression(Some(arrow::ipc::r#gen::Message::CompressionType::ZSTD))?;
        }
        Some(Compression::Lz4) => {
            b = b.try_with_compression(Some(
                arrow::ipc::r#gen::Message::CompressionType::LZ4_FRAME,
            ))?;
        }
        None => {}
    }
    let mut writer =
        arrow::ipc::writer::FileWriter::try_new_with_options(file, rb.schema().as_ref(), b)?;
    writer.write(&rb)?;
    writer.finish()?;
    Ok(())
}

/// For some reason, the record batch has to be mutable to access its schema metadata
fn write_parquet(rb: &mut RecordBatch, args: &Cli) -> anyhow::Result<()> {
    let file = File::create(&args.output)?;
    // TODO: ?snappy, gzip, ?brotli
    // TODO parquet encoding:
    // - RLE (useful for fragment_id)
    // - delta_binary_packed (useful for sample_id, parent_id)
    // - byte_stream_split (useful for x, y, z, radius)
    let mut b = parquet::file::properties::WriterProperties::builder();
    match args.compression {
        Some(Compression::Zstd) => {
            let level = parquet::basic::ZstdLevel::try_new(3)?;
            b = b.set_compression(parquet::basic::Compression::ZSTD(level));
        }
        Some(Compression::Lz4) => {
            b = b.set_compression(parquet::basic::Compression::LZ4_RAW);
        }
        None => {}
    }
    let mut kvs = vec![];
    for (k, v) in rb.schema_metadata_mut().iter() {
        kvs.push(KeyValue::new::<String>(k.clone(), v.clone()));
    }
    if !kvs.is_empty() {
        b = b.set_key_value_metadata(Some(kvs));
    }
    let props = b.build();
    let mut writer = parquet::arrow::ArrowWriter::try_new(file, rb.schema(), Some(props))?;
    writer.write(rb)?;
    writer.close()?;
    Ok(())
}

fn infer_output_format(path: &Path) -> anyhow::Result<OutputFormat> {
    let Some(ext) = path
        .extension()
        .and_then(|s| s.to_str().map(|s| s.to_lowercase()))
    else {
        anyhow::bail!("Could not infer output format from file extension");
    };

    match ext.as_str() {
        "arrow" | "feather" => Ok(OutputFormat::Ipc),
        "parquet" | "pqt" => Ok(OutputFormat::Parquet),
        _ => {
            anyhow::bail!("Could not infer output format from file extension");
        }
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let args = Cli::parse();
    let mut rb = read_swcs(&args)?;
    add_metadata(&mut rb, &args);
    let output_format = match args.output_format {
        Some(fmt) => fmt,
        None => infer_output_format(&args.output)?,
    };
    log::info!("Writing output in {:?} format", output_format);
    match output_format {
        OutputFormat::Ipc => write_ipc(rb, &args)?,
        OutputFormat::Parquet => write_parquet(&mut rb, &args)?,
    }

    println!("Done!");
    Ok(())
}

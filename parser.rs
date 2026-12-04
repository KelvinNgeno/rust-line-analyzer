use anyhow::{Context,Result};
use clap::Parser;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead,BufReader};
use std::path::PathBuf;

#[derive(Parser,Debug)]
#[command(author,version,about="Fast line-by-line log/text analyzer")]
struct Args{
    ///Path to input log,text,or CSV file
    #[arg(short, long)]
    file: PathBuf,

    ///Only analyze lines containing this text
    #[arg(short = 'm', long, default_value = "")]
    filter: String,
}

#[derive(Serialize)]
struct Summary{
    file:String,
    total_lines:usize,
    matched_lines:usize,
    top_words:Vec<(String,usize)>,
}
fn main()->Result<()>{
    let args=Args::parse();

    let file=File::open(&args.file)
    .with_context(||format!("Failed to open file:{}",args.file.display()))?;
let mut reader=BufReader::new(file);

let mut line=String::new();
let mut total_lines=0usize;
let mut matched_lines=0usize;
let mut word_counts:HashMap<String,usize>=HashMap::new();

loop{
    line.clear();
    let bytes_read=reader.read_line(&mut line)?;
    if bytes_read==0{
        break;
    }
    total_lines += 1;

    let trimmed=line.trim_end();
    if args.filter.is_empty()||trimmed.contains(&args.filter){
        matched_lines +=1;
        for token in trimmed.split(|c:char|!c.is_alphanumeric()){
            if token.len()>=3{
                *word_counts.entry(token.to_lowercase()).or_insert(0) +=1;
            }
        }
    }
}

let mut top_words:Vec<(String,usize)>=
word_counts.into_iter().collect();
 top_words.sort_by(|a,b|b.1.cmp(&a.1).then_with(||a.0.cmp(&b.0)));
 top_words.truncate(10);

 let summary=Summary{
    file:args.file.display().to_string(),
    total_lines,
    matched_lines,
    top_words,
 };
 println!("{}",serde_json::to_string_pretty(&summary)?);
 Ok(())
}
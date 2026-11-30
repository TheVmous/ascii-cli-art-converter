use clap::Parser;
use std::io::Cursor;
use image::ImageReader;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    filename: String,
}

fn main() {
    let args = Args::parse();
    println!("{}\n", args.filename);
    let img = ImageReader::open(args.filename);
    
    // so basically I presume we take this png, read it using the image library, 
    // run it thru the filters like the Sobel and the other one and then save that into a new image and spit it out?
    //change img to grey scale before sobel (computerphile said this?)
    // use gaussian blur first before sobel to cut down on noise?
}

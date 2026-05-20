use prost::Message;

pub mod im_proto {
    include!(concat!(env!("OUT_DIR"), "/im_proto.rs"));
}

fn main() {
    let hex_str = "08daec";
    let bytes = hex::decode(hex_str).unwrap(); // 需要 hex crate

    let frame = im_proto::Frame::decode(bytes.as_slice()).unwrap();
    println!("{:?}", frame);
}
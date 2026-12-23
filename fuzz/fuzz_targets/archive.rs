#![no_main]
use aleapix_core::{Archive,Limits};
use libfuzzer_sys::fuzz_target;
use sha2::{Digest,Sha256};
use std::io::Cursor;

fn exercise(bytes:Vec<u8>){
    let limits=Limits{archive_bytes:1<<20,images:32,dimension:128,image_bytes:65536,group_bytes:262144,metadata_bytes:4096,frame_bytes:262144,..Limits::default()};
    if let Ok(mut archive)=Archive::from_reader(Cursor::new(bytes),limits){
        for i in 0..archive.image_count(){let _=archive.decode(i);}
        let _=archive.decode(archive.image_count());
    }
}
fuzz_target!(|data:&[u8]|{
    exercise(data.to_vec());
    if data.len()>=48{
        let mut v=data.to_vec();
        let n=u32::from_le_bytes(v[8..12].try_into().unwrap()) as usize;
        let f=u32::from_le_bytes(v[12..16].try_into().unwrap()) as usize;
        if n<=32&&f<=32{
            let end=48+32*n+48*f;
            if end<=v.len(){let hash=Sha256::digest(&v[48..end]);v[16..48].copy_from_slice(&hash);exercise(v);}
        }
    }
});

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::error::Error;
use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Reverse;



// <run> <destination file> <source directory or file>
fn main()  -> Result<(), Box<dyn Error>>{
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        println!("Not enough args submitted");
        return Err("Not enough args submitted".into());
    }
    let cwd = Path::new(&args[0]);
    let destination_file = &args[1];
    let source = &args[2];

    let path = cwd.join(source);
    if !fs::exists(&path)? {
        return Err("source path does not exist".into());
    }
    let content = compress(path)?;
    fs::write(destination_file, content)?;

    return Ok(());
}

fn compress(path: PathBuf) -> Result<String, Box<dyn Error>>{
    let mut compressed = String::from("");
    if path.is_dir() {
        let mut dir_compressed = String::from("");
        for ls in fs::read_dir(&path)? {
            let ls = ls?;
            let ls_path = ls.path();
            let child_content = compress(ls_path)?;
            dir_compressed = dir_compressed + &*child_content
        }
        compressed = dir_compressed
    }else {
        let contents = fs::read_to_string(path)
            .expect("Should have been able to read the file");
        println!("With text:\n{contents}");
        let mut frequencies: HashMap<u8, i32> = HashMap::new();
        for char in contents.bytes(){
            *frequencies.entry(char).or_insert(0) += 1;
        }
        let mut heap: BinaryHeap<Reverse<Node<u8>>> = BinaryHeap::new();
        for char in frequencies{
            let node = Node::new(char.1, Some(Box::new(char.0)));
            heap.push(Reverse(node));
        }
        let mut huffman_tree: HuffmanTree<u8> =  HuffmanTree::new();
        while heap.len() > 1{
            let n1 = heap.pop();
            let n2 = heap.pop();

            let combined_frequency = &n1.as_ref().unwrap().0.frequency + n2.as_ref().unwrap().0.frequency;
            let mut n3: Node<u8> = Node::new(combined_frequency, None);
            n3.left = Some(Box::new(n1.unwrap().0));
            n3.right = Some(Box::new(n2.unwrap().0));
        }
        huffman_tree.root = Some(Box::new(heap.pop().unwrap().0));

        let mut dictionary: HashMap<u8, i32> = HashMap::new();
        // recursive function to do a preorder depth first
        // go through file and replace characters with bytecodes? do we need padding or something?
    }
   return Ok(compressed);
}
#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Node<T> {
    frequency: i32,
    value: Option<Box<T>>,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T> Node<T>{
    pub fn new(frequency: i32, value: Option<Box<T>>) -> Self{
        Self{
            frequency,
            value,
            left: None,
            right: None,
        }
    }
}

struct HuffmanTree<T>{
    pub root: Option<Box<Node<T>>>,
    depth: i32
}

impl<T> HuffmanTree<T>{
    pub fn new() -> Self{
        HuffmanTree {
            root: None,
            depth: 0
        }
    }
}

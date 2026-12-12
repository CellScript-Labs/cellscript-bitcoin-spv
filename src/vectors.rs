//! Independent encoding of the fixed bootstrap and the first two MMR extensions.
//! This is a fixture generator for exactly the pinned headers, not a consensus client.
use sha2::{Digest, Sha256};

const HEADERS: [&[u8; 80]; 3] = [
    include_bytes!("../fixtures/headers/0828576.bin"),
    include_bytes!("../fixtures/headers/0828577.bin"),
    include_bytes!("../fixtures/headers/0828578.bin"),
];

fn sha256d(data: &[u8]) -> [u8; 32] {
    Sha256::digest(Sha256::digest(data)).into()
}

fn testnet_genesis() -> [u8; 80] {
    let mut h = [0u8; 80];
    h[..4].copy_from_slice(&1u32.to_le_bytes());
    let mut merkle = hex::decode("4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b").unwrap();
    merkle.reverse();
    h[36..68].copy_from_slice(&merkle);
    h[68..72].copy_from_slice(&1296688602u32.to_le_bytes());
    h[72..76].copy_from_slice(&0x1d00ffffu32.to_le_bytes());
    h[76..].copy_from_slice(&414098458u32.to_le_bytes());
    let mut hash = sha256d(&h);
    hash.reverse();
    assert_eq!(hex::encode(hash), "000000000933ea01ad0ee984209779baaec3ced90fa3f408719526f8d77f4943");
    h
}

fn digest(lo: u32, hi: u32, work: u128, hash: &[u8; 32]) -> Vec<u8> {
    let mut b = lo.to_le_bytes().to_vec();
    b.extend(hi.to_le_bytes());
    b.extend(work.to_le_bytes());
    b.extend([0u8; 16]);
    b.extend(hash);
    assert_eq!(b.len(), 72);
    b
}

pub struct Chain {
    pub height: u32,
    pub flags: u8,
    headers: Vec<[u8; 80]>,
    work: u128,
}

impl Chain {
    pub fn testnet() -> Self {
        Self { height: 0, flags: 0x80, headers: vec![testnet_genesis()], work: 4_295_032_833 }
    }
    pub fn mainnet() -> Self {
        for w in HEADERS.windows(2) {
            assert_eq!(sha256d(w[0]), w[1][4..36]);
        }
        for h in HEADERS {
            assert_eq!(&h[72..76], &0x1703ba5du32.to_le_bytes());
        }
        Self { height: 828_576, flags: 0, headers: HEADERS.iter().map(|h| **h).collect(), work: 324_284_280_317_228_590_697_920 }
    }
    pub fn bootstrap(&self) -> Vec<u8> {
        [self.height.to_le_bytes().as_slice(), self.headers[0].as_slice()].concat()
    }
    fn leaf(&self, n: usize) -> Vec<u8> {
        let height = self.height + n as u32;
        digest(height, height, self.work, &sha256d(&self.headers[n]))
    }
    pub fn client(&self, id: u8, tip: usize) -> Vec<u8> {
        assert!(tip <= 2 && tip < self.headers.len());
        let mut root = self.leaf(0);
        // At three leaves the first peak is the root over A and B. Bag it with C.
        for n in 1..=tip {
            let hash = sha256d(&[sha256d(&root), sha256d(&self.leaf(n))].concat());
            root = digest(self.height, self.height + n as u32, self.work * (1 + n as u128), &hash);
        }
        let mut client = vec![id];
        client.extend(sha256d(&self.headers[tip]));
        client.extend(root);
        client.extend(&self.headers[0][68..76]);
        assert_eq!(client.len(), 113);
        client
    }
    pub fn initial(&self) -> Vec<Vec<u8>> {
        vec![vec![0], self.client(0, 0), self.client(1, 0), self.client(2, 0)]
    }
    pub fn update(&self, tip: usize) -> Vec<u8> {
        assert!((1..=2).contains(&tip));
        let mut headers = (tip as u32).to_le_bytes().to_vec();
        for header in &self.headers[1..=tip] {
            headers.extend(header);
        }
        let proof = [1u32.to_le_bytes().to_vec(), self.leaf(0)].concat();
        let second = 12 + headers.len() as u32;
        let total = second + proof.len() as u32;
        [total.to_le_bytes().to_vec(), 12u32.to_le_bytes().to_vec(), second.to_le_bytes().to_vec(), headers, proof].concat()
    }
}

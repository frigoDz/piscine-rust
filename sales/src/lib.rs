#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}

impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt: Vec<f32>,
}

impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Vec::new(),
            receipt: Vec::new(),
        }
    }

    pub fn insert_item(&mut self, s: &Store, ele: String) {
        if let Some(product) = s.products.iter().find(|product| product.0 == ele) {
            self.items.push(product.clone());
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let mut prices: Vec<f32> = self.items.iter().map(|item| item.1).collect();
        prices.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let free_count = prices.len() / 3;
        let total: f32 = prices.iter().sum();
        let free: f32 = prices.iter().take(free_count).sum();
        let factor = (total - free) / total;

        self.receipt = prices
            .iter()
            .map(|price| (price * factor * 100.0).round() / 100.0)
            .collect();

        self.receipt.clone()
    }
}

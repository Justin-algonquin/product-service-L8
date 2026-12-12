use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Dell Laptop".to_string(),
            price: 899.99,
            description: "Laptop for work and everyday productivity.".to_string(),
            image: "/laptop.svg".to_string()
        },
        Product {
            id: 2,
            name: "Samsung Smart TV".to_string(),
            price: 599.99,
            description: "4K Smart TV for home entertainment.".to_string(),
            image: "/tv.svg".to_string()
        },
        Product {
            id: 3,
            name: "Apple AirPods".to_string(),
            price: 179.99,
            description: "Wireless earbuds with high-quality audio.".to_string(),
            image: "/earbuds.svg".to_string()
        },
        Product {
            id: 4,
            name: "Logitech Wireless Mouse".to_string(),
            price: 39.99,
            description: "Comfortable wireless mouse for everyday use.".to_string(),
            image: "/mouse.svg".to_string()
        },
        Product {
            id: 5,
            name: "Sony Headphones".to_string(),
            price: 249.99,
            description: "Wireless headphones with immersive sound.".to_string(),
            image: "/headphones.svg".to_string()
        }
    ]
}

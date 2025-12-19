use std::fmt::Display;
use std::fs::File;
use std::io::Write;
use log::debug;
use simplelog::*;

struct BNode<K: PartialOrd+Display+Copy, const M: usize> {
    children: [Option<Box<BNode<K, M>>>; M],
    keys: [Option<K>; M],
}

struct BTree<K: PartialOrd+Display+Copy, const M: usize> {
    branch: usize,
    root: BNode<K, M>
}

impl<K: PartialOrd+Display+Copy, const M: usize> BTree<K, M> {
    pub fn new() -> Self {
        let root = BNode {
            children: std::array::from_fn(|_| Option::None),
            keys: std::array::from_fn(|_| Option::None),
        };

        return BTree { branch: M, root: root };
    }

    pub fn insert(&mut self, item: K) {
        self.root.insert(item);
    }
}

impl<K: PartialOrd+Display+Copy, const M: usize> Display for BNode<K, M> {

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let keys: Vec<String> = self.keys
            .iter()
            .map(|key| match key {
                Some(value) => value.to_string(),
                None => "_".to_string(),
            })
            .collect();
        write!(f, "[{}]", keys.join(", "))
    }

}

impl<K: PartialOrd+Display+Copy, const M: usize> BNode<K, M> {
    pub fn deep_display(&self, level: usize) -> String {
        self.format_with_indent(level, 0)
    }

    fn format_with_indent(&self, max_level: usize, current_depth: usize) -> String {
        // Cria a indentação baseada na profundidade atual
        let indent = "    ".repeat(current_depth);
        
        // Usa a implementação de Display que você já criou para o nó atual
        let mut result = format!("{}{}\n", indent, self.to_string());

        // Se ainda não atingimos o nível máximo, processamos os filhos
        if current_depth < max_level {
            for child_option in self.children.iter() {
                if let Some(child_node) = child_option {
                    // Chamada recursiva aumentando a profundidade
                    result.push_str(&child_node.format_with_indent(max_level, current_depth + 1));
                }
            }
        }
        
        result
    }

    pub fn sprout(&self) -> BNode<K, M> {
        return BNode {
            children: std::array::from_fn(|_| Option::None),
            keys: std::array::from_fn(|_| Option::None),
        };
    }

    pub fn total_keys(&self) -> usize {
        return self.keys.iter().filter(|x| x.is_some()).count();
    }

    pub fn total_children(&self) -> usize {
        return self.children.iter().filter(|x| x.is_some()).count();
    }

    pub fn insert(&mut self, item: K) {
        debug!("Trying insert of {} at {} node;", item, self.to_string());
        let mut pos: usize = 0;

        for key in self.keys.iter() {
            if !key.is_some() {
                break
            }
            if item < *key.as_ref().unwrap() {
                break
            }
            
            pos += 1
        }

        let number_of_keys = self.total_keys();

        if self.total_children() > 0 {
            self.children[(pos+1)/2].as_mut().unwrap().insert(item);
            return
        }

        if pos < number_of_keys {
            self.keys.copy_within(pos..number_of_keys, pos + 1);
        }

        self.keys[pos] = Some(item);
        debug!("Successfull insert with result {}", self);
        
        self.balance();
        

    }

    fn balance(&mut self) {
        if self.total_keys() > (self.children.len() as f32 / 2f32).ceil() as usize {
            debug!("Trying SPLIT at {}", self);

            let pos_parent_key = (self.keys.len() as f32 / 2f32).floor() as usize;
            let mut lesser = self.sprout();
            let mut bigger = self.sprout();

            for i in 0..(pos_parent_key) {
                lesser.keys[0] = self.keys[i].take();
            }

            for i in (pos_parent_key+1)..self.keys.len() {
                bigger.keys[0] = self.keys[i].take()
            }

            self.keys.swap(0, pos_parent_key);
            self.children[0] = Some(Box::new(lesser));
            self.children[1] = Some(Box::new(bigger));

            debug!("Sucessfull SPLIT in {} with childs {}, {}", 
                self, 
                self.children[0].as_ref().unwrap(), 
                self.children[1].as_ref().unwrap());


        }
        
    }


}


fn main() {
    CombinedLogger::init(vec![
        WriteLogger::new(
            LevelFilter::Debug,
            Config::default(),
            File::create("btree.log").unwrap()
        ),
    ]).unwrap();

    let mut btree: BTree<usize, 3> = BTree::new();
    for i in [30, 40, 15, 20, 80]  {
        btree.insert(i);

    }
    // btree.insert(40);
    // btree.insert(15);
    // btree.insert(20);
    // btree.insert(80);
    // btree.insert(10);
    debug!("Tree snapshot:\n{}", btree.root.deep_display(10))
}

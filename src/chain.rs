use crate::error::{MarkovError, Result};
use rand::Rng;
use rand::seq::IndexedRandom;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Chain {
    order: usize,
    transitions: HashMap<Vec<String>, Vec<String>>,
    starting_prefix: Vec<String>,
}

impl Chain {
    pub fn train(tokens: &[String], order: usize) -> Result<Self> {
        if order == 0 {
            return Err(MarkovError::InvalidOrder);
        }
        if tokens.len() <= order {
            return Err(MarkovError::InputTooShort {
                order,
                needed: order + 1,
                got: tokens.len(),
            });
        }

        let mut transitions: HashMap<Vec<String>, Vec<String>> = HashMap::new();
        let starting_prefix = tokens[..order].to_vec();

        for window in tokens.windows(order + 1) {
            let prefix = window[..order].to_vec();
            let next = window[order].clone();
            transitions.entry(prefix).or_default().push(next);
        }

        Ok(Self {
            order,
            transitions,
            starting_prefix,
        })
    }

    pub fn generate<R: Rng + ?Sized>(&self, length: usize, rng: &mut R) -> Vec<String> {
        self.generate_from(&self.starting_prefix, length, rng)
    }

    pub fn generate_from<R: Rng + ?Sized>(
        &self,
        seed: &[String],
        length: usize,
        rng: &mut R,
    ) -> Vec<String> {
        let mut out: Vec<String> = seed.to_vec();

        while out.len() < length {
            if out.len() < self.order {
                break;
            }
            let prefix: Vec<String> = out[out.len() - self.order..].to_vec();
            match self.transitions.get(&prefix) {
                Some(followers) if !followers.is_empty() => {
                    let next = followers.choose(rng).cloned().unwrap();
                    out.push(next);
                }
                _ => break,
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn strings(slices: &[&str]) -> Vec<String> {
        slices.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn records_transitions_correctly() {
        let input = strings(&["the", "cat", "sat", "on", "the", "mat"]);
        let chain = Chain::train(&input, 1).unwrap();

        let after_the = chain.transitions.get(&strings(&["the"])).unwrap();
        assert_eq!(after_the.len(), 2);
        assert!(after_the.contains(&"cat".to_string()));
        assert!(after_the.contains(&"mat".to_string()));

        assert_eq!(
            chain.transitions.get(&strings(&["cat"])).unwrap(),
            &strings(&["sat"])
        );
    }

    #[test]
    fn generation_only_produces_known_tokens() {
        let input = strings(&["a", "b", "c", "d", "e"]);
        let chain = Chain::train(&input, 1).unwrap();
        let vocab: std::collections::HashSet<_> = input.iter().cloned().collect();

        let mut rng = StdRng::seed_from_u64(0);
        let out = chain.generate(50, &mut rng);

        for token in &out {
            assert!(vocab.contains(token), "unknown token: {token}");
        }
    }
}

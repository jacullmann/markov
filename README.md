# markov

A small Rust CLI that learns the statistical structure of a text and 
generates new text in the same style. Implemented using n-gram statistics,
no AI/ML libraries. 

## Sample output

Trained on *Alice's Adventures in Wonderland* (~26,000 words):

```
$ markov --order 1 --length 80
Down the Rabbit started violently, dropped his first figure!” said the
cook tulip-roots instead of the verses on one, or Longitude I’ve offended
tone, exactly as the procession came rattling in hand, it is!” “Why did not
otherwise than suet; Yet you like,” said the Gryphon in the sea, some tarts,
And will do, so on; then, when I’m sure to size,” Alice had been, it to
turn or your tongue!” added looking up and after it, he came, carried
```

```
$ markov --order 2 --length 80
Down the Rabbit-Hole Alice was more and more sounds of broken glass,
from which she concluded that it was indeed: she was small enough to get
out of sight, they were all crowded round her, about the temper of your
flamingo. Shall I try the whole pack rose up into a cucumber-frame, or
something of the sense, and the cool fountains. The Queen’s Croquet-Ground
A large rose-tree stood near the entrance of the hall: in fact she was small
enough
```

```
$ markov --mode char --order 8 --length 200
Down the bottle, saying to explain it as you go on? It’s by far the
most confusing the Queen said “The fourth.”

“Two days wrong!” sighed deeply, and the court was a table
in the world! Oh, my dear! L
```

## How it works

A Markov chain text generator builds sentences by learning
simple statistics from a text. It scans the input and records which
tokens tend to follow a given sequence of tokens. This sequence is
called the order. For example, with order 2, the model looks at pairs of words
and stores what word typically comes next after each pair.

To generate text, it starts with a valid prefix and
repeatedly chooses the next token based only on what was seen
after that prefix in the training data. Then the prefix is shifted
forward and the process repeats. Over time, this produces sentences
that are similar to the style of the original text.

In this implementation, the first prefix of the corpus is always
used as the starting point – which is why every Alice run begins
with "Down the Rabbit-Hole".

A simple example: in the text "the cat sat on the mat the cat ran",
an order-1 model learns that "the" can be followed by "cat" or "mat",
and "cat" can be followed by "sat" or "ran".

This idea goes back to Claude Shannon (1948) in "A Mathematical Theory of Communication",
where he demonstrated that language structure can be approximated using n-gram statistics.

## Usage

```
# Default: 200 words at order 2, using the built-in Alice corpus
cargo run --release

# Higher order: output stays closer to the source text
cargo run --release -- --order 4 --length 500

# Character-level mode
cargo run --release -- --mode char --order 8 --length 500

# Your own text
cargo run --release -- --input shakespeare.txt --order 3
```

| Flag        | Default       | Description                                            |
|-------------|---------------|--------------------------------------------------------|
| `--input`   | built-in      | Path to a text file. Uses the Alice corpus if omitted. |
| `--order`   | `2`           | Length of the conditioning prefix.                     |
| `--length`  | `200`         | Number of tokens to generate.                          |
| `--mode`    | `word`        | Tokenisation: `word` or `char`.                        |

## Effect of order

The same generator at four different orders, word-level, 80 tokens each:

**Order 1** — locally English-shaped, globally chaotic:

```
Down the Duchess?” “Hush! Hush!” said the Queen. “Their heads off?” shouted the Queen
shouted the subject. “Ten hours a minute or they _could!_ I’m somebody to you?
I should have our breath.’ ‘I’ll try Geography. London is a small cake, but she could see
a low voice, “Why not?” said Alice: “besides, that’s about for life before, and Alice
to do it.” (And, as I shall get into Alice’s, and fork with me,” said the Queen till
she felt
```

**Order 2** — short coherent phrases, jumpy topic shifts:

```
Down the Rabbit-Hole Alice was not here before,” said the Mock Turtle sang this,
very slowly and sadly:— “Will you walk a little bird as soon as look at me like that!”
But she went hunting about, and called out “The Queen! The Queen!” and the two creatures
got so much into the air off all its feet at the corners: next the ten courtiers;
these were ornamented all over their heads. She felt very curious to see its meaning.
```

**Order 4** — almost verbatim reproduction of the source:

```
Down the Rabbit-Hole Alice was beginning to get very tired of sitting by her sister
on the bank, and of having nothing to do: once or twice she had peeped into the book
her sister was reading, but it had no pictures or conversations in it, “and what is
the use of a procession,” thought she, “if people had all to lie down upon their
faces, so that they couldn’t see it?” So she stood still where she was, and
```

Grammatical correctness rises with order, but so does the model's tendency to
recite the original. Look at the order-4 sample: it isn't really generating;
it's quoting. That's the fundamental trade-off of n-gram models:
lower order means more surprise but more nonsense ("creativity"), higher order means coherence
but at the expense of originality.

## Limitations

- The model does not understand meaning or context. But to be fair, neither do
  trillion-parameter models.
- Generation can dead-end. If the model walks into a prefix that has no
  recorded successor (which happens at the end of the corpus), it may produce 
  far fewer tokens than expected.
- High order plus a small corpus = verbatim reproduction. As shown above,
  at order 4 on Alice, the model essentially recites the book.
- Memory grows linearly with input size; tokens are stored as full
  Strings without deduplication.

## Development

```
cargo test       # run unit tests
cargo run        # run the program
```

## References

- Shannon, C. E. (1948). *A Mathematical Theory of Communication.*
- *Alice's Adventures in Wonderland* by Lewis Carroll, via
  [Project Gutenberg](https://www.gutenberg.org/ebooks/11).

## License

MIT — see [LICENSE](./LICENSE).
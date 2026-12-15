# LLM from scratch in Rust, one paper at a time

A language model built by hand in Rust with no dependencies, by implementing
the papers that led to it in the order they were written: from gradient
descent in 1847 to the architecture of current open models.

Every line is written by hand. No textbook is the guide; the papers are.

## Ground rules

- Zero dependencies. `Cargo.toml` has no crates. Tensors, matrix
  multiplication, automatic differentiation, optimizers, the tokenizer and the
  random number generator are all written here.
- One paper at a time. A paper is finished when its "done when" is true and a
  note about it is written.
- Every operation's gradient is checked numerically before anything uses it.
- The plain three-loop matrix multiplication is kept as the reference for
  every faster version.
- All randomness is seeded, so runs are repeatable.
- Reproduce the idea at small scale, not the paper's reported numbers.

## Method for each paper

1. Read the paper. For the oldest ones, read for the idea, not the notation.
2. Write down, on paper, what is computed and what its gradient is.
3. Implement from those notes.
4. Check gradients numerically, then check behaviour against the "done when".
5. Write an entry in `NOTES.md`: what the paper added, what was hard, what
   the paper left out.

## Groundwork (no paper)

- [ ] **G1. A seeded random number generator with normal values**
  - Done when: Mean and variance of samples are as expected
- [ ] **G2. A tensor: flat storage plus a shape; create, index, reshape**
  - Done when: Unit tests pass
- [ ] **G3. Naive matrix multiplication**
  - Done when: Matches cases worked by hand
- [ ] **G4. A numerical gradient checker, in double precision**
  - Done when: Agrees with a derivative worked by hand

G1 is needed from paper 2, G2 to G4 from paper 4.

## Stage 1: learning by descent

- [ ] **1. Cauchy, 1847, "Méthode générale pour la résolution des systèmes d'équations simultanées"**
  - Build: Gradient descent on a function of a few variables
  - Done when: It finds the minimum of a quadratic and of a harder curved function
- [ ] **2. Robbins and Monro, 1951, "A Stochastic Approximation Method"**
  - Build: Stochastic gradient descent
  - Done when: It fits a line to noisy points using one sample at a time
- [ ] **3. Rosenblatt, 1958, "The Perceptron: A Probabilistic Model for Information Storage and Organization in the Brain"**
  - Build: A perceptron
  - Done when: It separates linearly separable points and fails on XOR
- [ ] **4. Rumelhart, Hinton and Williams, 1986, "Learning Representations by Back-propagating Errors"**
  - Build: Backpropagation as a tape-based automatic differentiation engine; a multi-layer network
  - Done when: Every gradient passes the checker; the network learns XOR

## Stage 2: language as prediction

- [ ] **5. Shannon, 1951, "Prediction and Entropy of Printed English"**
  - Build: Character n-gram models; entropy and perplexity
  - Done when: Perplexity falls as n grows; generated text looks more like English
- [ ] **6. Bengio, Ducharme, Vincent and Jauvin, 2003, "A Neural Probabilistic Language Model"**
  - Build: Embeddings feeding a small network; softmax and cross-entropy
  - Done when: It beats the n-gram model's perplexity on held-out text
- [ ] **7. Elman, 1990, "Finding Structure in Time"**
  - Build: A recurrent network with backpropagation through time
  - Done when: It learns a simple sequence task the feed-forward model cannot
- [ ] **8. Hochreiter and Schmidhuber, 1997, "Long Short-Term Memory"**
  - Build: An LSTM
  - Done when: It remembers across a gap where the plain recurrent network fails
- [ ] **9. Sutskever, Vinyals and Le, 2014, "Sequence to Sequence Learning with Neural Networks" (arXiv:1409.3215)**
  - Build: An encoder and a decoder
  - Done when: It reverses or copies short sequences
- [ ] **10. Bahdanau, Cho and Bengio, 2014, "Neural Machine Translation by Jointly Learning to Align and Translate" (arXiv:1409.0473)**
  - Build: Attention over the encoder's states
  - Done when: It handles longer sequences than paper 9; attention weights line up sensibly

## Stage 3: making deep networks train

- [ ] **11. Glorot and Bengio, 2010, "Understanding the Difficulty of Training Deep Feedforward Neural Networks"; He and others, 2015, "Delving Deep into Rectifiers" (arXiv:1502.01852)**
  - Build: Weight initialization schemes
  - Done when: Activation sizes stay stable through ten layers
- [ ] **12. Srivastava and others, 2014, "Dropout: A Simple Way to Prevent Neural Networks from Overfitting"**
  - Build: Dropout
  - Done when: The gap between training and held-out loss shrinks
- [ ] **13. Kingma and Ba, 2014, "Adam" (arXiv:1412.6980); Loshchilov and Hutter, 2017, "Decoupled Weight Decay Regularization" (arXiv:1711.05101)**
  - Build: Adam, then AdamW
  - Done when: Faster convergence than plain SGD on the model from paper 6
- [ ] **14. He, Zhang, Ren and Sun, 2015, "Deep Residual Learning for Image Recognition" (arXiv:1512.03385)**
  - Build: Residual connections
  - Done when: A deep network trains where the same network without them does not
- [ ] **15. Ba, Kiros and Hinton, 2016, "Layer Normalization" (arXiv:1607.06450)**
  - Build: Layer normalization
  - Done when: Gradient check passes; training is more stable
- [ ] **16. Hendrycks and Gimpel, 2016, "Gaussian Error Linear Units" (arXiv:1606.08415)**
  - Build: GELU
  - Done when: Gradient check passes
- [ ] **17. Sennrich, Haddow and Birch, 2016, "Neural Machine Translation of Rare Words with Subword Units" (arXiv:1508.07909)**
  - Build: Byte-pair encoding: train, encode, decode
  - Done when: Text survives a round trip; vocabulary size is controllable

## Stage 4: the transformer and GPT

- [ ] **18. Vaswani and others, 2017, "Attention Is All You Need" (arXiv:1706.03762)**
  - Build: Scaled dot-product and multi-head attention, positional encoding, the transformer block
  - Done when: It solves the task from paper 10 without recurrence
- [ ] **19. Radford and others, 2018, "Improving Language Understanding by Generative Pre-Training"**
  - Build: A decoder-only model with a causal mask; pre-train, then fine-tune on a small task
  - Done when: Pre-training improves the fine-tuned result
- [ ] **20. Radford and others, 2019, "Language Models are Unsupervised Multitask Learners"**
  - Build: GPT-2 small; a reader for the published weights
  - Done when: Generated text from the published weights is coherent
- [ ] **21. Holtzman and others, 2019, "The Curious Case of Neural Text Degeneration" (arXiv:1904.09751)**
  - Build: Temperature, top-k and nucleus sampling
  - Done when: Samples are less repetitive than greedy decoding

## Stage 5: after GPT-2

- [ ] **22. Zhang and Sennrich, 2019, "Root Mean Square Layer Normalization" (arXiv:1910.07467)**
  - Build: RMSNorm
  - Done when: Gradient check passes; trains as well as layer norm
- [ ] **23. Shazeer, 2020, "GLU Variants Improve Transformer" (arXiv:2002.05202)**
  - Build: The SwiGLU feed-forward layer
  - Done when: Gradient check passes
- [ ] **24. Su and others, 2021, "RoFormer: Enhanced Transformer with Rotary Position Embedding" (arXiv:2104.09864)**
  - Build: Rotary position embeddings
  - Done when: The model works beyond the lengths it was trained on better than before
- [ ] **25. Ainslie and others, 2023, "GQA: Training Generalized Multi-Query Transformer Models" (arXiv:2305.13245)**
  - Build: Grouped-query attention; a key-value cache for generation
  - Done when: Same outputs with and without the cache; generation is faster
- [ ] **26. Touvron and others, 2023, "LLaMA: Open and Efficient Foundation Language Models" (arXiv:2302.13971)**
  - Build: A block combining papers 22 to 25, with normalization before each sub-layer
  - Done when: A small model in this style trains and generates
- [ ] **27. Hu and others, 2021, "LoRA: Low-Rank Adaptation of Large Language Models" (arXiv:2106.09685)**
  - Build: Low-rank fine-tuning
  - Done when: Fine-tuning changes behaviour while training a small fraction of the weights
- [ ] **28. Jacob and others, 2018, "Quantization and Training of Neural Networks for Efficient Integer-Arithmetic-Only Inference" (arXiv:1712.05877)**
  - Build: 8-bit quantized inference
  - Done when: Output quality is close to full precision at a quarter of the size
- [ ] **29. Shazeer and others, 2017, "Outrageously Large Neural Networks: The Sparsely-Gated Mixture-of-Experts Layer" (arXiv:1701.06538)**
  - Build: A mixture-of-experts layer
  - Done when: Different inputs route to different experts
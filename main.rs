use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// ============================================================================
// 1. RASTGELE SAYI ÜRETECİ (XorShift64 - Harici crate yok)
// ============================================================================
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    fn from_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(123456789);
        Self::new(nanos ^ 0x517cc1b727220a95)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn gen_range(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper
    }
}

// ============================================================================
// 2. TÜRKÇE UYUMLU KELİME TABANLI (WORD-LEVEL) TOKENIZER
// ============================================================================
fn tr_lowercase(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'I' => out.push('ı'),
            'İ' => out.push('i'),
            'Ç' => out.push('ç'),
            'Ğ' => out.push('ğ'),
            'Ö' => out.push('ö'),
            'Ş' => out.push('ş'),
            'Ü' => out.push('ü'),
            _ => {
                for lc in c.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}

fn tokenize_text(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    let mut current = String::new();

    while i < text.len() {
        let rest = &text[i..];
        if rest.starts_with("<S>") || rest.starts_with("<C>") || rest.starts_with("<B>") {
            if !current.is_empty() {
                out.push(tr_lowercase(&current));
                current.clear();
            }
            out.push(rest[..3].to_string());
            i += 3;
            continue;
        }
        let c = rest.chars().next().unwrap();
        if c.is_whitespace() {
            if !current.is_empty() {
                out.push(tr_lowercase(&current));
                current.clear();
            }
        } else if matches!(c, '.' | ',' | '!' | '?' | ':' | ';' | '(' | ')' | '"') {
            if !current.is_empty() {
                out.push(tr_lowercase(&current));
                current.clear();
            }
            out.push(c.to_string());
        } else {
            current.push(c);
        }
        i += c.len_utf8();
    }
    if !current.is_empty() {
        out.push(tr_lowercase(&current));
    }
    out
}

struct Vocab {
    tokens: Vec<String>,
    token_to_id: HashMap<String, usize>,
}

impl Vocab {
    fn from_corpus(corpus: &str, max_vocab: usize) -> Self {
        let mut tokens = Vec::new();
        let mut token_to_id = HashMap::new();

        for special in ["<S>", "<C>", "<B>", "<UNK>"] {
            let s = special.to_string();
            token_to_id.insert(s.clone(), tokens.len());
            tokens.push(s);
        }

        let mut freq: HashMap<String, usize> = HashMap::new();
        for tok in tokenize_text(corpus) {
            if !matches!(tok.as_str(), "<S>" | "<C>" | "<B>" | "<UNK>") {
                *freq.entry(tok).or_insert(0) += 1;
            }
        }

        let mut pairs: Vec<(String, usize)> = freq.into_iter().collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        for (tok, _) in pairs {
            if tokens.len() >= max_vocab {
                break;
            }
            if !token_to_id.contains_key(&tok) {
                token_to_id.insert(tok.clone(), tokens.len());
                tokens.push(tok);
            }
        }

        Self { tokens, token_to_id }
    }

    fn len(&self) -> usize {
        self.tokens.len()
    }

    fn encode(&self, text: &str) -> Vec<usize> {
        tokenize_text(text)
            .into_iter()
            .map(|tok| *self.token_to_id.get(&tok).unwrap_or(&3)) // 3 = <UNK>
            .collect()
    }

    fn detokenize(&self, ids: &[usize]) -> String {
        let mut out = String::new();
        for &id in ids {
            let tok = self.tokens.get(id).map(|s| s.as_str()).unwrap_or("");
            if tok.is_empty() || matches!(tok, "<S>" | "<C>" | "<B>" | "<UNK>") {
                continue;
            }
            let is_punct = matches!(tok, "." | "," | "!" | "?" | ":" | ";" | ")");
            if !out.is_empty() && !is_punct && !out.ends_with('(') {
                out.push(' ');
            }
            out.push_str(tok);
        }
        out
    }
}

// ============================================================================
// 3. PARAMETRE VE ADAM OPTİMİZATÖRÜ
// ============================================================================
struct Param {
    data: Vec<f32>,
    grad: Vec<f32>,
    m: Vec<f32>,
    v: Vec<f32>,
}

impl Param {
    fn zeros(size: usize) -> Self {
        Self {
            data: vec![0.0; size],
            grad: vec![0.0; size],
            m: vec![0.0; size],
            v: vec![0.0; size],
        }
    }

    fn from_data(data: Vec<f32>) -> Self {
        let size = data.len();
        Self {
            data,
            grad: vec![0.0; size],
            m: vec![0.0; size],
            v: vec![0.0; size],
        }
    }

    fn xavier(rows: usize, cols: usize, rng: &mut Rng) -> Self {
        let size = rows * cols;
        let limit = (6.0 / (rows + cols) as f32).sqrt();
        let mut data = Vec::with_capacity(size);
        for _ in 0..size {
            data.push((rng.next_f32() * 2.0 - 1.0) * limit);
        }
        Self::from_data(data)
    }

    fn zero_grad(&mut self) {
        self.grad.fill(0.0);
    }
}

#[inline]
fn sigmoid(x: f32) -> f32 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let ex = x.exp();
        ex / (1.0 + ex)
    }
}

fn mat_vec_mul_add(x: &[f32], w: &[f32], out: &mut [f32]) {
    let in_dim = x.len();
    let out_dim = out.len();
    for i in 0..in_dim {
        let xi = x[i];
        let row = &w[i * out_dim..(i + 1) * out_dim];
        for j in 0..out_dim {
            out[j] += xi * row[j];
        }
    }
}

fn mat_t_vec_mul_add(w: &[f32], dy: &[f32], dx: &mut [f32]) {
    let in_dim = dx.len();
    let out_dim = dy.len();
    for i in 0..in_dim {
        let row = &w[i * out_dim..(i + 1) * out_dim];
        let mut sum = 0.0f32;
        for j in 0..out_dim {
            sum += row[j] * dy[j];
        }
        dx[i] += sum;
    }
}

fn outer_add(x: &[f32], dy: &[f32], dw: &mut [f32]) {
    let in_dim = x.len();
    let out_dim = dy.len();
    for i in 0..in_dim {
        let xi = x[i];
        let drow = &mut dw[i * out_dim..(i + 1) * out_dim];
        for j in 0..out_dim {
            drow[j] += xi * dy[j];
        }
    }
}

fn softmax(logits: &[f32], temp: f32) -> Vec<f32> {
    let t = if temp < 1e-4 { 1e-4 } else { temp };
    let mut max_val = f32::NEG_INFINITY;
    for &v in logits {
        let scaled = v / t;
        if scaled > max_val {
            max_val = scaled;
        }
    }
    let mut probs = Vec::with_capacity(logits.len());
    let mut sum = 0.0f32;
    for &v in logits {
        let p = ((v / t) - max_val).exp();
        probs.push(p);
        sum += p;
    }
    for p in &mut probs {
        *p /= sum;
    }
    probs
}

fn expand_cols(old: &[f32], rows: usize, old_cols: usize, new_cols: usize, rng: &mut Rng) -> Param {
    let mut out = vec![0.0f32; rows * new_cols];
    let limit = (6.0 / (rows + new_cols) as f32).sqrt() * 0.4;
    for r in 0..rows {
        for c in 0..old_cols {
            out[r * new_cols + c] = old[r * old_cols + c];
        }
        for c in old_cols..new_cols {
            out[r * new_cols + c] = (rng.next_f32() * 2.0 - 1.0) * limit;
        }
    }
    Param::from_data(out)
}

fn expand_square(old: &[f32], old_dim: usize, new_dim: usize, rng: &mut Rng) -> Param {
    let mut out = vec![0.0f32; new_dim * new_dim];
    let limit = (6.0 / (new_dim * 2) as f32).sqrt() * 0.4;
    for r in 0..new_dim {
        for c in 0..new_dim {
            if r < old_dim && c < old_dim {
                out[r * new_dim + c] = old[r * old_dim + c];
            } else {
                out[r * new_dim + c] = (rng.next_f32() * 2.0 - 1.0) * limit;
            }
        }
    }
    Param::from_data(out)
}

fn expand_vec(old: &[f32], new_len: usize) -> Param {
    let mut out = vec![0.0f32; new_len];
    let copy_len = old.len().min(new_len);
    out[..copy_len].copy_from_slice(&old[..copy_len]);
    Param::from_data(out)
}

fn expand_rows_zero(old: &[f32], old_rows: usize, new_rows: usize, cols: usize) -> Param {
    let mut out = vec![0.0f32; new_rows * cols];
    out[..old_rows * cols].copy_from_slice(old);
    Param::from_data(out)
}

// ============================================================================
// 4. 2 KATMANLI KELİME TABANLI GRU KATMANI VE MODELİ
// ============================================================================
struct GruLayer {
    in_dim: usize,
    h_dim: usize,
    w_z: Param,
    u_z: Param,
    b_z: Param,
    w_r: Param,
    u_r: Param,
    b_r: Param,
    w_n: Param,
    u_n: Param,
    b_n: Param,
}

struct GruLayerCache {
    x: Vec<f32>,
    h_prev: Vec<f32>,
    z: Vec<f32>,
    r: Vec<f32>,
    h_tilde: Vec<f32>,
    h_next: Vec<f32>,
}

impl GruLayer {
    fn new(in_dim: usize, h_dim: usize, rng: &mut Rng) -> Self {
        Self {
            in_dim,
            h_dim,
            w_z: Param::xavier(in_dim, h_dim, rng),
            u_z: Param::xavier(h_dim, h_dim, rng),
            b_z: Param::zeros(h_dim),
            w_r: Param::xavier(in_dim, h_dim, rng),
            u_r: Param::xavier(h_dim, h_dim, rng),
            b_r: Param::zeros(h_dim),
            w_n: Param::xavier(in_dim, h_dim, rng),
            u_n: Param::xavier(h_dim, h_dim, rng),
            b_n: Param::zeros(h_dim),
        }
    }

    fn param_count(&self) -> usize {
        self.w_z.data.len()
            + self.u_z.data.len()
            + self.b_z.data.len()
            + self.w_r.data.len()
            + self.u_r.data.len()
            + self.b_r.data.len()
            + self.w_n.data.len()
            + self.u_n.data.len()
            + self.b_n.data.len()
    }

    fn params_mut(&mut self) -> [&mut Param; 9] {
        [
            &mut self.w_z,
            &mut self.u_z,
            &mut self.b_z,
            &mut self.w_r,
            &mut self.u_r,
            &mut self.b_r,
            &mut self.w_n,
            &mut self.u_n,
            &mut self.b_n,
        ]
    }

    fn forward(&self, x: &[f32], h_prev: &[f32]) -> GruLayerCache {
        let mut az = self.b_z.data.clone();
        mat_vec_mul_add(x, &self.w_z.data, &mut az);
        mat_vec_mul_add(h_prev, &self.u_z.data, &mut az);
        let z: Vec<f32> = az.into_iter().map(sigmoid).collect();

        let mut ar = self.b_r.data.clone();
        mat_vec_mul_add(x, &self.w_r.data, &mut ar);
        mat_vec_mul_add(h_prev, &self.u_r.data, &mut ar);
        let r: Vec<f32> = ar.into_iter().map(sigmoid).collect();

        let mut r_h = vec![0.0f32; self.h_dim];
        for i in 0..self.h_dim {
            r_h[i] = r[i] * h_prev[i];
        }
        let mut an = self.b_n.data.clone();
        mat_vec_mul_add(x, &self.w_n.data, &mut an);
        mat_vec_mul_add(&r_h, &self.u_n.data, &mut an);
        let h_tilde: Vec<f32> = an.into_iter().map(|v| v.tanh()).collect();

        let mut h_next = vec![0.0f32; self.h_dim];
        for i in 0..self.h_dim {
            h_next[i] = (1.0 - z[i]) * h_prev[i] + z[i] * h_tilde[i];
        }

        GruLayerCache {
            x: x.to_vec(),
            h_prev: h_prev.to_vec(),
            z,
            r,
            h_tilde,
            h_next,
        }
    }

    fn backward(&mut self, c: &GruLayerCache, dh: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let h_dim = self.h_dim;
        let mut dh_tilde = vec![0.0f32; h_dim];
        let mut dz = vec![0.0f32; h_dim];
        let mut dh_prev = vec![0.0f32; h_dim];

        for i in 0..h_dim {
            dh_tilde[i] = dh[i] * c.z[i];
            dz[i] = dh[i] * (c.h_tilde[i] - c.h_prev[i]);
            dh_prev[i] = dh[i] * (1.0 - c.z[i]);
        }

        let mut da_n = vec![0.0f32; h_dim];
        let mut r_h = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            da_n[i] = dh_tilde[i] * (1.0 - c.h_tilde[i] * c.h_tilde[i]);
            r_h[i] = c.r[i] * c.h_prev[i];
            self.b_n.grad[i] += da_n[i];
        }
        outer_add(&c.x, &da_n, &mut self.w_n.grad);
        outer_add(&r_h, &da_n, &mut self.u_n.grad);

        let mut d_rh = vec![0.0f32; h_dim];
        mat_t_vec_mul_add(&self.u_n.data, &da_n, &mut d_rh);

        let mut dr = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            dr[i] = d_rh[i] * c.h_prev[i];
            dh_prev[i] += d_rh[i] * c.r[i];
        }

        let mut da_z = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            da_z[i] = dz[i] * c.z[i] * (1.0 - c.z[i]);
            self.b_z.grad[i] += da_z[i];
        }
        outer_add(&c.x, &da_z, &mut self.w_z.grad);
        outer_add(&c.h_prev, &da_z, &mut self.u_z.grad);
        mat_t_vec_mul_add(&self.u_z.data, &da_z, &mut dh_prev);

        let mut da_r = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            da_r[i] = dr[i] * c.r[i] * (1.0 - c.r[i]);
            self.b_r.grad[i] += da_r[i];
        }
        outer_add(&c.x, &da_r, &mut self.w_r.grad);
        outer_add(&c.h_prev, &da_r, &mut self.u_r.grad);
        mat_t_vec_mul_add(&self.u_r.data, &da_r, &mut dh_prev);

        let mut dx = vec![0.0f32; self.in_dim];
        mat_t_vec_mul_add(&self.w_n.data, &da_n, &mut dx);
        mat_t_vec_mul_add(&self.w_z.data, &da_z, &mut dx);
        mat_t_vec_mul_add(&self.w_r.data, &da_r, &mut dx);

        (dx, dh_prev)
    }

    fn expand_dims(&mut self, new_in_dim: usize, new_h_dim: usize, rng: &mut Rng) {
        let old_in = self.in_dim;
        let old_h = self.h_dim;

        // Önce giriş boyutu büyüdüyse satırları genişlet, sonra çıkış sütunlarını
        let expand_w = |w: &[f32], r_old: usize, r_new: usize, c_old: usize, c_new: usize, rng: &mut Rng| -> Param {
            let mut tmp = vec![0.0f32; r_new * c_new];
            let limit = (6.0 / (r_new + c_new) as f32).sqrt() * 0.4;
            for r in 0..r_new {
                for c in 0..c_new {
                    if r < r_old && c < c_old {
                        tmp[r * c_new + c] = w[r * c_old + c];
                    } else {
                        tmp[r * c_new + c] = (rng.next_f32() * 2.0 - 1.0) * limit;
                    }
                }
            }
            Param::from_data(tmp)
        };

        self.w_z = expand_w(&self.w_z.data, old_in, new_in_dim, old_h, new_h_dim, rng);
        self.u_z = expand_square(&self.u_z.data, old_h, new_h_dim, rng);
        self.b_z = expand_vec(&self.b_z.data, new_h_dim);

        self.w_r = expand_w(&self.w_r.data, old_in, new_in_dim, old_h, new_h_dim, rng);
        self.u_r = expand_square(&self.u_r.data, old_h, new_h_dim, rng);
        self.b_r = expand_vec(&self.b_r.data, new_h_dim);

        self.w_n = expand_w(&self.w_n.data, old_in, new_in_dim, old_h, new_h_dim, rng);
        self.u_n = expand_square(&self.u_n.data, old_h, new_h_dim, rng);
        self.b_n = expand_vec(&self.b_n.data, new_h_dim);

        self.in_dim = new_in_dim;
        self.h_dim = new_h_dim;
    }
}

struct DeepGruModel {
    vocab_size: usize,
    embed_dim: usize,
    hidden_dim: usize,
    emb: Param,
    l1: GruLayer,
    l2: GruLayer,
    w_out: Param,
    b_out: Param,
}

impl DeepGruModel {
    fn new(vocab_size: usize, embed_dim: usize, hidden_dim: usize, rng: &mut Rng) -> Self {
        Self {
            vocab_size,
            embed_dim,
            hidden_dim,
            emb: Param::xavier(vocab_size, embed_dim, rng),
            l1: GruLayer::new(embed_dim, hidden_dim, rng),
            l2: GruLayer::new(hidden_dim, hidden_dim, rng),
            w_out: Param::xavier(hidden_dim, vocab_size, rng),
            b_out: Param::zeros(vocab_size),
        }
    }

    fn expand_hidden(&mut self, add_neurons: usize, rng: &mut Rng) {
        let old_h = self.hidden_dim;
        let new_h = old_h + add_neurons;
        self.l1.expand_dims(self.embed_dim, new_h, rng);
        self.l2.expand_dims(new_h, new_h, rng);
        self.w_out = expand_rows_zero(&self.w_out.data, old_h, new_h, self.vocab_size);
        self.hidden_dim = new_h;
    }

    fn param_count(&self) -> usize {
        self.emb.data.len()
            + self.l1.param_count()
            + self.l2.param_count()
            + self.w_out.data.len()
            + self.b_out.data.len()
    }

    fn zero_grad(&mut self) {
        self.emb.zero_grad();
        for p in self.l1.params_mut() {
            p.zero_grad();
        }
        for p in self.l2.params_mut() {
            p.zero_grad();
        }
        self.w_out.zero_grad();
        self.b_out.zero_grad();
    }

    fn step_forward(
        &self,
        x_id: usize,
        h1_prev: &[f32],
        h2_prev: &[f32],
    ) -> (GruLayerCache, GruLayerCache, Vec<f32>, Vec<f32>) {
        let e_vec = &self.emb.data[x_id * self.embed_dim..(x_id + 1) * self.embed_dim];
        let c1 = self.l1.forward(e_vec, h1_prev);
        let c2 = self.l2.forward(&c1.h_next, h2_prev);

        let mut logits = self.b_out.data.clone();
        mat_vec_mul_add(&c2.h_next, &self.w_out.data, &mut logits);
        let probs = softmax(&logits, 1.0);
        (c1, c2, logits, probs)
    }

    fn train_sequence(&mut self, tokens: &[usize], step: usize, lr: f32) -> f32 {
        let seq_len = tokens.len() - 1;
        let mut h1 = vec![0.0f32; self.hidden_dim];
        let mut h2 = vec![0.0f32; self.hidden_dim];
        let mut caches = Vec::with_capacity(seq_len);
        let mut total_loss = 0.0f32;

        for t in 0..seq_len {
            let x_id = tokens[t];
            let y_id = tokens[t + 1];
            let (c1, c2, _logits, probs) = self.step_forward(x_id, &h1, &h2);
            total_loss += -probs[y_id].max(1e-9).ln();
            h1 = c1.h_next.clone();
            h2 = c2.h_next.clone();
            caches.push((x_id, c1, c2, probs));
        }

        self.zero_grad();
        let mut dh1_next = vec![0.0f32; self.hidden_dim];
        let mut dh2_next = vec![0.0f32; self.hidden_dim];
        let inv_len = 1.0 / seq_len as f32;

        for t in (0..seq_len).rev() {
            let y_id = tokens[t + 1];
            let (x_id, c1, c2, probs) = &caches[t];

            let mut dlogits = probs.clone();
            dlogits[y_id] -= 1.0;
            for v in &mut dlogits {
                *v *= inv_len;
            }

            outer_add(&c2.h_next, &dlogits, &mut self.w_out.grad);
            for v in 0..self.vocab_size {
                self.b_out.grad[v] += dlogits[v];
            }

            let mut dh2 = dh2_next.clone();
            mat_t_vec_mul_add(&self.w_out.data, &dlogits, &mut dh2);

            let (dh1_from_l2, dh2_prev) = self.l2.backward(c2, &dh2);
            let mut dh1 = dh1_next.clone();
            for i in 0..self.hidden_dim {
                dh1[i] += dh1_from_l2[i];
            }

            let (de, dh1_prev) = self.l1.backward(c1, &dh1);
            let emb_grad_slice = &mut self.emb.grad[x_id * self.embed_dim..(x_id + 1) * self.embed_dim];
            for i in 0..self.embed_dim {
                emb_grad_slice[i] += de[i];
            }

            dh1_next = dh1_prev;
            dh2_next = dh2_prev;
        }

        self.clip_and_adam_step(step, lr);
        total_loss * inv_len
    }

    fn clip_and_adam_step(&mut self, step: usize, lr: f32) {
        let max_norm = 5.0f32;
        let mut norm_sq = 0.0f32;

        let mut all: Vec<&mut Param> = Vec::with_capacity(21);
        all.push(&mut self.emb);
        for p in self.l1.params_mut() {
            all.push(p);
        }
        for p in self.l2.params_mut() {
            all.push(p);
        }
        all.push(&mut self.w_out);
        all.push(&mut self.b_out);

        for p in &all {
            for &g in &p.grad {
                norm_sq += g * g;
            }
        }
        let norm = norm_sq.sqrt();
        let scale = if norm > max_norm { max_norm / norm } else { 1.0 };

        let beta1 = 0.9f32;
        let beta2 = 0.999f32;
        let eps = 1e-8f32;
        let t = step as i32;
        let b1_corr = 1.0 - beta1.powi(t);
        let b2_corr = 1.0 - beta2.powi(t);

        for p in all {
            for i in 0..p.data.len() {
                let g = p.grad[i] * scale;
                p.m[i] = beta1 * p.m[i] + (1.0 - beta1) * g;
                p.v[i] = beta2 * p.v[i] + (1.0 - beta2) * g * g;
                let m_hat = p.m[i] / b1_corr;
                let v_hat = p.v[i] / b2_corr;
                p.data[i] -= lr * m_hat / (v_hat.sqrt() + eps);
            }
        }
    }

    fn generate(
        &self,
        vocab: &Vocab,
        prompt: &str,
        temp: f32,
        max_tokens: usize,
        rng: &mut Rng,
    ) -> String {
        let prompt_ids = vocab.encode(prompt);
        let mut h1 = vec![0.0f32; self.hidden_dim];
        let mut h2 = vec![0.0f32; self.hidden_dim];
        let mut last_logits = vec![0.0f32; self.vocab_size];

        for &id in &prompt_ids {
            let (c1, c2, logits, _) = self.step_forward(id, &h1, &h2);
            h1 = c1.h_next;
            h2 = c2.h_next;
            last_logits = logits;
        }

        let mut generated_ids = Vec::new();
        for _ in 0..max_tokens {
            // Repetition penalty + <UNK> bastırma
            let mut adj = last_logits.clone();
            adj[0] = -1e9; // <S>
            adj[1] = -1e9; // <C>
            adj[3] = -1e9; // <UNK>
            for &prev_id in &generated_ids {
                if adj[prev_id] > 0.0 {
                    adj[prev_id] /= 1.25;
                } else {
                    adj[prev_id] *= 1.25;
                }
            }

            // Top-K (k=15) filtreleme
            let probs_all = softmax(&adj, temp);
            let mut indexed: Vec<(usize, f32)> = probs_all.into_iter().enumerate().collect();
            indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            indexed.truncate(15);

            let sum_k: f32 = indexed.iter().map(|x| x.1).sum();
            let r = rng.next_f32() * sum_k;
            let mut cdf = 0.0f32;
            let mut next_id = indexed[0].0;
            for (idx, p) in &indexed {
                cdf += *p;
                if r <= cdf {
                    next_id = *idx;
                    break;
                }
            }

            if next_id == 2 {
                break; // <B>
            }
            generated_ids.push(next_id);

            let (c1, c2, logits, _) = self.step_forward(next_id, &h1, &h2);
            h1 = c1.h_next;
            h2 = c2.h_next;
            last_logits = logits;
        }
        vocab.detokenize(&generated_ids)
    }

    fn save_bin(&self, vocab: &Vocab, path: &str) -> io::Result<()> {
        let mut f = File::create(path)?;
        f.write_all(b"MLL2")?; // 2-Katmanlı Word-Level GRU formatı
        f.write_all(&(vocab.tokens.len() as u32).to_le_bytes())?;
        for tok in &vocab.tokens {
            let bytes = tok.as_bytes();
            f.write_all(&(bytes.len() as u32).to_le_bytes())?;
            f.write_all(bytes)?;
        }
        f.write_all(&(self.embed_dim as u32).to_le_bytes())?;
        f.write_all(&(self.hidden_dim as u32).to_le_bytes())?;

        let tensors = [
            &self.emb.data,
            &self.l1.w_z.data, &self.l1.u_z.data, &self.l1.b_z.data,
            &self.l1.w_r.data, &self.l1.u_r.data, &self.l1.b_r.data,
            &self.l1.w_n.data, &self.l1.u_n.data, &self.l1.b_n.data,
            &self.l2.w_z.data, &self.l2.u_z.data, &self.l2.b_z.data,
            &self.l2.w_r.data, &self.l2.u_r.data, &self.l2.b_r.data,
            &self.l2.w_n.data, &self.l2.u_n.data, &self.l2.b_n.data,
            &self.w_out.data,
            &self.b_out.data,
        ];
        for vec_data in tensors {
            f.write_all(&(vec_data.len() as u32).to_le_bytes())?;
            for &val in vec_data {
                f.write_all(&val.to_le_bytes())?;
            }
        }
        Ok(())
    }

    fn load_bin(path: &str) -> io::Result<(Self, Vocab)> {
        let mut f = File::open(path)?;
        let mut magic = [0u8; 4];
        f.read_exact(&mut magic)?;
        if &magic != b"MLL2" {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Geçersiz model.bin"));
        }

        let read_u32 = |file: &mut File| -> io::Result<u32> {
            let mut buf = [0u8; 4];
            file.read_exact(&mut buf)?;
            Ok(u32::from_le_bytes(buf))
        };

        let vocab_len = read_u32(&mut f)? as usize;
        let mut tokens = Vec::with_capacity(vocab_len);
        let mut token_to_id = HashMap::new();
        for idx in 0..vocab_len {
            let len = read_u32(&mut f)? as usize;
            let mut buf = vec![0u8; len];
            f.read_exact(&mut buf)?;
            let s = String::from_utf8(buf)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "UTF-8 hatası"))?;
            token_to_id.insert(s.clone(), idx);
            tokens.push(s);
        }
        let vocab = Vocab { tokens, token_to_id };

        let embed_dim = read_u32(&mut f)? as usize;
        let hidden_dim = read_u32(&mut f)? as usize;
        let mut rng = Rng::new(1);
        let mut model = Self::new(vocab_len, embed_dim, hidden_dim, &mut rng);

        let read_vec = |file: &mut File| -> io::Result<Vec<f32>> {
            let len = read_u32(file)? as usize;
            let mut raw = vec![0u8; len * 4];
            file.read_exact(&mut raw)?;
            let mut out = Vec::with_capacity(len);
            for chunk in raw.chunks_exact(4) {
                out.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
            }
            Ok(out)
        };

        model.emb.data = read_vec(&mut f)?;
        model.l1.w_z.data = read_vec(&mut f)?;
        model.l1.u_z.data = read_vec(&mut f)?;
        model.l1.b_z.data = read_vec(&mut f)?;
        model.l1.w_r.data = read_vec(&mut f)?;
        model.l1.u_r.data = read_vec(&mut f)?;
        model.l1.b_r.data = read_vec(&mut f)?;
        model.l1.w_n.data = read_vec(&mut f)?;
        model.l1.u_n.data = read_vec(&mut f)?;
        model.l1.b_n.data = read_vec(&mut f)?;
        model.l2.w_z.data = read_vec(&mut f)?;
        model.l2.u_z.data = read_vec(&mut f)?;
        model.l2.b_z.data = read_vec(&mut f)?;
        model.l2.w_r.data = read_vec(&mut f)?;
        model.l2.u_r.data = read_vec(&mut f)?;
        model.l2.b_r.data = read_vec(&mut f)?;
        model.l2.w_n.data = read_vec(&mut f)?;
        model.l2.u_n.data = read_vec(&mut f)?;
        model.l2.b_n.data = read_vec(&mut f)?;
        model.w_out.data = read_vec(&mut f)?;
        model.b_out.data = read_vec(&mut f)?;

        Ok((model, vocab))
    }
}

const EMBEDDED_DATASET: &str = "\
<S>merhaba kanka nasılsın<C>iyiyim kanka senden naber<B>
<S>selam kanka<C>selam kanka hoş geldin<B>
<S>rust dili nasıl<C>çok hızlı ve güvenli kanka öğrenmeye değer<B>
";

fn load_dataset() -> (String, &'static str) {
    if Path::new("sohbet.txt").exists() {
        if let Ok(content) = std::fs::read_to_string("sohbet.txt") {
            if !content.trim().is_empty() {
                return (content, "sohbet.txt");
            }
        }
    }
    (EMBEDDED_DATASET.to_string(), "Gömülü Veri Seti")
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let train_only = args.iter().any(|a| a == "--train-only");

    println!("=========================================================");
    println!("  Saf Rust Mini-LLM (2 Katmanlı Word-Level GRU)");
    println!("=========================================================");

    let mut rng = Rng::from_time();
    let model_path = "model.bin";
    let mut should_train = true;
    let mut continue_from_saved = false;

    if !train_only && Path::new(model_path).exists() {
        println!("\nDiskte kayıtlı '{}' bulundu.", model_path);
        print!("  [1] Kayıtlı modeli yükle ve sohbet et\n  [2] Sıfırdan eğit\nSeçiminiz (1/2): ");
        io::stdout().flush().unwrap();
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        if choice.trim() == "1" {
            should_train = false;
        }
    } else if train_only && Path::new(model_path).exists() {
        continue_from_saved = true;
    }

    let (model, vocab) = if should_train {
        let (corpus, source_name) = load_dataset();
        let max_vocab = 10000; // Maksimum 10.000 kelimelik dev sözlük
        let mut vocab = Vocab::from_corpus(&corpus, max_vocab);
        let embed_dim = 128;
        let initial_hidden_dim = 320;
        let mut init_rng = Rng::new(42);

        let (mut model, prev_params, prev_h, mode_label, total_steps, lr) = if continue_from_saved {
            if let Ok((mut loaded_m, loaded_v)) = DeepGruModel::load_bin(model_path) {
                if loaded_v.len() == vocab.len() {
                    vocab = loaded_v;
                    let old_p = loaded_m.param_count();
                    let old_h = loaded_m.hidden_dim;
                    if old_h < 512 {
                        loaded_m.expand_hidden(16, &mut rng);
                        (loaded_m, old_p, old_h, "Gece Büyümesi (+16 Nöron/Katman & Fine-Tune)", 1200usize, 0.0012f32)
                    } else {
                        (loaded_m, old_p, old_h, "Gece Eğitimi (Maksimum 512 Nöron)", 1200usize, 0.001f32)
                    }
                } else {
                    let m = DeepGruModel::new(vocab.len(), embed_dim, initial_hidden_dim, &mut init_rng);
                    let p = m.param_count();
                    (m, p, initial_hidden_dim, "Yeni Sözlük -> Sıfırdan Eğitim", 2000usize, 0.0025f32)
                }
            } else {
                let m = DeepGruModel::new(vocab.len(), embed_dim, initial_hidden_dim, &mut init_rng);
                let p = m.param_count();
                (m, p, initial_hidden_dim, "İlk Kurulum Eğitimi (2 Katmanlı GRU)", 2000usize, 0.0025f32)
            }
        } else {
            let m = DeepGruModel::new(vocab.len(), embed_dim, initial_hidden_dim, &mut init_rng);
            let p = m.param_count();
            (m, p, initial_hidden_dim, "İlk Kurulum Eğitimi (2 Katmanlı GRU)", 2000usize, 0.0025f32)
        };

        let new_params = model.param_count();
        let added_params = new_params.saturating_sub(prev_params);

        let samples: Vec<Vec<usize>> = corpus
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .map(|l| vocab.encode(l))
            .filter(|ids| ids.len() >= 4)
            .collect();

        println!("\nEğitim Modu       : {}", mode_label);
        println!("Veri Kaynağı      : {}", source_name);
        println!("Örnek Sayısı      : {}", samples.len());
        println!("Kelime Dağarcığı  : {} kelime", vocab.len());
        println!("Gizli Katman (H)  : {} -> {} nöron (x2 katman)", prev_h, model.hidden_dim);
        println!("Toplam Parametre  : {} (+{} yeni)", new_params, added_params);
        println!("\nEğitim başlıyor...\n");

        let mut running_loss = 0.0f32;
        let mut last_avg_loss = 0.0f32;

        for step in 1..=total_steps {
            let idx = rng.gen_range(samples.len());
            let loss = model.train_sequence(&samples[idx], step, lr);
            running_loss += loss;

            if step % 100 == 0 {
                last_avg_loss = running_loss / 100.0;
                println!("Adım {:>4}/{} | Ortalama Loss: {:.4}", step, total_steps, last_avg_loss);
                running_loss = 0.0;
            }
        }

        model.save_bin(&vocab, model_path).expect("model.bin kaydedilemedi");
        println!("\nModel '{}' dosyasına kaydedildi.", model_path);

        let (loaded_model, loaded_vocab) =
            DeepGruModel::load_bin(model_path).expect("model.bin okunamadı");

        let test_q1 = "merhaba kanka nasılsın";
        let test_a1 = loaded_model.generate(&loaded_vocab, &format!("<S>{}<C>", test_q1), 0.5, 40, &mut rng);
        let test_q2 = "rust dili nasıl";
        let test_a2 = loaded_model.generate(&loaded_vocab, &format!("<S>{}<C>", test_q2), 0.5, 40, &mut rng);

        let status_text = format!(
            "PARAMS={}\nVOCAB={}\nLOSS={:.4}\n",
            loaded_model.param_count(),
            loaded_vocab.len(),
            last_avg_loss
        );
        let _ = std::fs::write("status.txt", &status_text);

        if let Ok(pages_url) = env::var("PAGES_URL") {
            let now_tr = env::var("NOW_TR").unwrap_or_else(|_| "Güncel".to_string());
            let readme_content = format!(
                "# Saf Rust Mini-LLM (2 Katmanlı Word-Level GRU)\n\n\
Harici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış **milyon+ parametreli**, geniş kelime dağarcıklı Türkçe yapay zeka modeli. Her commit'te ve her gece **03:00 (TRT)**'te otomatik olarak eğitilir, her katmanına **+16 nöron** ekleyerek büyür ve canlı web arayüzünü yayınlar.\n\n\
## Canlı Sohbet (GitHub Pages)\n\
- **Web Arayüzü:** [{pages_url}]({pages_url})\n\n\
## Anlık Model Durumu\n\
| Özellik | Değer |\n\
| :--- | :--- |\n\
| **Son Güncelleme** | `{now_tr}` |\n\
| **Mimari** | 2 Katmanlı Word-Level GRU (Top-K + Repetition Penalty) |\n\
| **Eğitim Modu** | {mode_label} |\n\
| **Toplam Parametre** | **{params}** (Önceki: {prev_params}, Eklenen: +{added_params}) |\n\
| **Gizli Katman (H)** | {prev_h} → **{new_h}** nöron (x2 katman) |\n\
| **Kelime Dağarcığı (V)** | **{vocab_len} kelime** |\n\
| **Veri Kaynağı** | `{source_name}` ({samples_len} örnek) |\n\
| **Son Tur Adımı** | {total_steps} adım |\n\
| **Son Ortalama Loss** | `{loss:.4}` |\n\n\
## Anlık Örnek Çıktılar\n\
- **Sen:** `{test_q1}`  \n  **Kanka:** `{test_a1}`\n\
- **Sen:** `{test_q2}`  \n  **Kanka:** `{test_a2}`\n\n\
## Mobil Kullanım (3 Adım)\n\
1. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın.\n\
2. Veri setini büyütmek için `sohbet.txt` dosyasını güncelleyip commit atın (her commit'te model ve `README.md` yenilenir).\n\
3. Her gece **03:00 (TRT)**'te GitHub Actions otomatik çalışır ve nöron/parametre sayısını artırır.\n",
                pages_url = pages_url,
                now_tr = now_tr,
                mode_label = mode_label,
                params = loaded_model.param_count(),
                prev_params = prev_params,
                added_params = added_params,
                prev_h = prev_h,
                new_h = loaded_model.hidden_dim,
                vocab_len = loaded_vocab.len(),
                source_name = source_name,
                samples_len = samples.len(),
                total_steps = total_steps,
                loss = last_avg_loss,
                test_q1 = test_q1,
                test_a1 = test_a1,
                test_q2 = test_q2,
                test_a2 = test_a2,
            );
            let _ = std::fs::write("README.md", readme_content);
        }

        println!(
            "Doğrulama: '{}' diskten tekrar okundu ({} parametre, {} kelime).\n",
            model_path,
            loaded_model.param_count(),
            loaded_vocab.len()
        );
        (loaded_model, loaded_vocab)
    } else {
        let (loaded_model, loaded_vocab) =
            DeepGruModel::load_bin(model_path).expect("model.bin okunamadı");
        println!(
            "\n'{}' yüklendi ({} parametre, {} kelime).",
            model_path,
            loaded_model.param_count(),
            loaded_vocab.len()
        );
        (loaded_model, loaded_vocab)
    };

    if train_only {
        return;
    }

    let mut temperature = 0.6f32;
    println!("=========================================================");
    println!("  Kanka ile Sohbet Başladı! (Temperature: {:.2})", temperature);
    println!("  Komutlar: '/temp 0.8' (yaratıcılık), '/cikis' (çıkış)");
    println!("=========================================================\n");

    let stdin = io::stdin();
    loop {
        print!("Sen: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() {
            break;
        }
        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "/cikis" || trimmed == "exit" || trimmed == "quit" {
            println!("Kanka: Görüşürüz kanka, kendine iyi bak!");
            break;
        }
        if let Some(val_str) = trimmed.strip_prefix("/temp ") {
            if let Ok(new_t) = val_str.trim().parse::<f32>() {
                temperature = new_t.clamp(0.05, 2.0);
                println!("-> Temperature {:.2} olarak ayarlandı.\n", temperature);
            } else {
                println!("-> Geçersiz değer. Örnek: /temp 0.7\n");
            }
            continue;
        }

        let prompt = format!("<S>{}<C>", trimmed);
        let reply = model.generate(&vocab, &prompt, temperature, 40, &mut rng);
        println!("Kanka: {}\n", reply);
    }
}

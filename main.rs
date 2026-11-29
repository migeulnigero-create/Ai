use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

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

struct Vocab {
    tokens: Vec<String>,
    token_to_id: HashMap<String, usize>,
}

impl Vocab {
    fn from_corpus(corpus: &str) -> Self {
        let mut tokens = Vec::new();
        let mut token_to_id = HashMap::new();

        for special in ["<S>", "<C>", "<B>"] {
            let s = special.to_string();
            token_to_id.insert(s.clone(), tokens.len());
            tokens.push(s);
        }

        let base_chars = "abcçdefgğhıijklmnoöprsştuüvyzwqxABCÇDEFGĞHIİJKLMNOÖPRSŞTUÜVYZWQX0123456789 .,!?:'\"-()\n";
        for c in base_chars.chars() {
            let s = c.to_string();
            if !token_to_id.contains_key(&s) {
                token_to_id.insert(s.clone(), tokens.len());
                tokens.push(s);
            }
        }

        let mut i = 0;
        while i < corpus.len() {
            let rest = &corpus[i..];
            if rest.starts_with("<S>") || rest.starts_with("<C>") || rest.starts_with("<B>") {
                i += 3;
                continue;
            }
            let c = rest.chars().next().unwrap();
            let s = c.to_string();
            if !token_to_id.contains_key(&s) {
                token_to_id.insert(s.clone(), tokens.len());
                tokens.push(s);
            }
            i += c.len_utf8();
        }

        Self { tokens, token_to_id }
    }

    fn len(&self) -> usize {
        self.tokens.len()
    }

    fn encode(&self, text: &str) -> Vec<usize> {
        let mut ids = Vec::new();
        let mut i = 0;
        while i < text.len() {
            let rest = &text[i..];
            if rest.starts_with("<S>") {
                ids.push(0);
                i += 3;
                continue;
            } else if rest.starts_with("<C>") {
                ids.push(1);
                i += 3;
                continue;
            } else if rest.starts_with("<B>") {
                ids.push(2);
                i += 3;
                continue;
            }
            let c = rest.chars().next().unwrap();
            let s = c.to_string();
            if let Some(&id) = self.token_to_id.get(&s) {
                ids.push(id);
            } else if let Some(&space_id) = self.token_to_id.get(" ") {
                ids.push(space_id);
            }
            i += c.len_utf8();
        }
        ids
    }

    fn decode_token(&self, id: usize) -> &str {
        self.tokens.get(id).map(|s| s.as_str()).unwrap_or("")
    }
}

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
    let limit = (6.0 / (rows + new_cols) as f32).sqrt() * 0.5;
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
    let limit = (6.0 / (new_dim * 2) as f32).sqrt() * 0.5;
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

struct GruStepCache {
    x_id: usize,
    h_prev: Vec<f32>,
    z: Vec<f32>,
    r: Vec<f32>,
    h_tilde: Vec<f32>,
    h_next: Vec<f32>,
    probs: Vec<f32>,
}

struct GruModel {
    vocab_size: usize,
    embed_dim: usize,
    hidden_dim: usize,
    emb: Param,
    w_z: Param,
    u_z: Param,
    b_z: Param,
    w_r: Param,
    u_r: Param,
    b_r: Param,
    w_n: Param,
    u_n: Param,
    b_n: Param,
    w_out: Param,
    b_out: Param,
}

impl GruModel {
    fn new(vocab_size: usize, embed_dim: usize, hidden_dim: usize, rng: &mut Rng) -> Self {
        Self {
            vocab_size,
            embed_dim,
            hidden_dim,
            emb: Param::xavier(vocab_size, embed_dim, rng),
            w_z: Param::xavier(embed_dim, hidden_dim, rng),
            u_z: Param::xavier(hidden_dim, hidden_dim, rng),
            b_z: Param::zeros(hidden_dim),
            w_r: Param::xavier(embed_dim, hidden_dim, rng),
            u_r: Param::xavier(hidden_dim, hidden_dim, rng),
            b_r: Param::zeros(hidden_dim),
            w_n: Param::xavier(embed_dim, hidden_dim, rng),
            u_n: Param::xavier(hidden_dim, hidden_dim, rng),
            b_n: Param::zeros(hidden_dim),
            w_out: Param::xavier(hidden_dim, vocab_size, rng),
            b_out: Param::zeros(vocab_size),
        }
    }

    fn expand_hidden(&mut self, add_neurons: usize, rng: &mut Rng) {
        let old_h = self.hidden_dim;
        let new_h = old_h + add_neurons;
        let e = self.embed_dim;
        let v = self.vocab_size;

        self.w_z = expand_cols(&self.w_z.data, e, old_h, new_h, rng);
        self.u_z = expand_square(&self.u_z.data, old_h, new_h, rng);
        self.b_z = expand_vec(&self.b_z.data, new_h);

        self.w_r = expand_cols(&self.w_r.data, e, old_h, new_h, rng);
        self.u_r = expand_square(&self.u_r.data, old_h, new_h, rng);
        self.b_r = expand_vec(&self.b_r.data, new_h);

        self.w_n = expand_cols(&self.w_n.data, e, old_h, new_h, rng);
        self.u_n = expand_square(&self.u_n.data, old_h, new_h, rng);
        self.b_n = expand_vec(&self.b_n.data, new_h);

        self.w_out = expand_rows_zero(&self.w_out.data, old_h, new_h, v);
        self.hidden_dim = new_h;
    }

    fn param_count(&self) -> usize {
        self.emb.data.len()
            + self.w_z.data.len()
            + self.u_z.data.len()
            + self.b_z.data.len()
            + self.w_r.data.len()
            + self.u_r.data.len()
            + self.b_r.data.len()
            + self.w_n.data.len()
            + self.u_n.data.len()
            + self.b_n.data.len()
            + self.w_out.data.len()
            + self.b_out.data.len()
    }

    fn all_params_mut(&mut self) -> [&mut Param; 12] {
        [
            &mut self.emb,
            &mut self.w_z,
            &mut self.u_z,
            &mut self.b_z,
            &mut self.w_r,
            &mut self.u_r,
            &mut self.b_r,
            &mut self.w_n,
            &mut self.u_n,
            &mut self.b_n,
            &mut self.w_out,
            &mut self.b_out,
        ]
    }

    fn zero_grad(&mut self) {
        for p in self.all_params_mut() {
            p.zero_grad();
        }
    }

    fn step_forward(&self, x_id: usize, h_prev: &[f32]) -> (Vec<f32>, Vec<f32>, GruStepCache) {
        let e_dim = self.embed_dim;
        let h_dim = self.hidden_dim;
        let e_vec = &self.emb.data[x_id * e_dim..(x_id + 1) * e_dim];

        let mut az = self.b_z.data.clone();
        mat_vec_mul_add(e_vec, &self.w_z.data, &mut az);
        mat_vec_mul_add(h_prev, &self.u_z.data, &mut az);
        let z: Vec<f32> = az.into_iter().map(sigmoid).collect();

        let mut ar = self.b_r.data.clone();
        mat_vec_mul_add(e_vec, &self.w_r.data, &mut ar);
        mat_vec_mul_add(h_prev, &self.u_r.data, &mut ar);
        let r: Vec<f32> = ar.into_iter().map(sigmoid).collect();

        let mut r_h = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            r_h[i] = r[i] * h_prev[i];
        }
        let mut an = self.b_n.data.clone();
        mat_vec_mul_add(e_vec, &self.w_n.data, &mut an);
        mat_vec_mul_add(&r_h, &self.u_n.data, &mut an);
        let h_tilde: Vec<f32> = an.into_iter().map(|v| v.tanh()).collect();

        let mut h_next = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            h_next[i] = (1.0 - z[i]) * h_prev[i] + z[i] * h_tilde[i];
        }

        let mut logits = self.b_out.data.clone();
        mat_vec_mul_add(&h_next, &self.w_out.data, &mut logits);
        let probs = softmax(&logits, 1.0);

        let cache = GruStepCache {
            x_id,
            h_prev: h_prev.to_vec(),
            z,
            r,
            h_tilde,
            h_next: h_next.clone(),
            probs,
        };

        (h_next, logits, cache)
    }

    fn train_sequence(&mut self, tokens: &[usize], step: usize, lr: f32) -> f32 {
        let seq_len = tokens.len() - 1;
        let mut h = vec![0.0f32; self.hidden_dim];
        let mut caches = Vec::with_capacity(seq_len);
        let mut total_loss = 0.0f32;

        for t in 0..seq_len {
            let x_id = tokens[t];
            let y_id = tokens[t + 1];
            let (h_next, _logits, cache) = self.step_forward(x_id, &h);
            let p_target = cache.probs[y_id].max(1e-9);
            total_loss += -p_target.ln();
            h = h_next;
            caches.push(cache);
        }

        self.zero_grad();
        let mut dh_next = vec![0.0f32; self.hidden_dim];
        let inv_len = 1.0 / seq_len as f32;

        for t in (0..seq_len).rev() {
            let y_id = tokens[t + 1];
            let c = &caches[t];
            let e_dim = self.embed_dim;
            let h_dim = self.hidden_dim;
            let e_vec = &self.emb.data[c.x_id * e_dim..(c.x_id + 1) * e_dim];

            let mut dlogits = c.probs.clone();
            dlogits[y_id] -= 1.0;
            for v in &mut dlogits {
                *v *= inv_len;
            }

            outer_add(&c.h_next, &dlogits, &mut self.w_out.grad);
            for v in 0..self.vocab_size {
                self.b_out.grad[v] += dlogits[v];
            }

            let mut dh = dh_next.clone();
            mat_t_vec_mul_add(&self.w_out.data, &dlogits, &mut dh);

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
            outer_add(e_vec, &da_n, &mut self.w_n.grad);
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
            outer_add(e_vec, &da_z, &mut self.w_z.grad);
            outer_add(&c.h_prev, &da_z, &mut self.u_z.grad);
            mat_t_vec_mul_add(&self.u_z.data, &da_z, &mut dh_prev);

            let mut da_r = vec![0.0f32; h_dim];
            for i in 0..h_dim {
                da_r[i] = dr[i] * c.r[i] * (1.0 - c.r[i]);
                self.b_r.grad[i] += da_r[i];
            }
            outer_add(e_vec, &da_r, &mut self.w_r.grad);
            outer_add(&c.h_prev, &da_r, &mut self.u_r.grad);
            mat_t_vec_mul_add(&self.u_r.data, &da_r, &mut dh_prev);

            let mut de = vec![0.0f32; e_dim];
            mat_t_vec_mul_add(&self.w_n.data, &da_n, &mut de);
            mat_t_vec_mul_add(&self.w_z.data, &da_z, &mut de);
            mat_t_vec_mul_add(&self.w_r.data, &da_r, &mut de);
            let emb_grad_slice = &mut self.emb.grad[c.x_id * e_dim..(c.x_id + 1) * e_dim];
            for i in 0..e_dim {
                emb_grad_slice[i] += de[i];
            }

            dh_next = dh_prev;
        }

        self.clip_and_adam_step(step, lr);
        total_loss * inv_len
    }

    fn clip_and_adam_step(&mut self, step: usize, lr: f32) {
        let max_norm = 5.0f32;
        let mut norm_sq = 0.0f32;
        for p in self.all_params_mut() {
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

        for p in self.all_params_mut() {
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

    fn generate(&self, vocab: &Vocab, prompt: &str, temp: f32, max_len: usize, rng: &mut Rng) -> String {
        let prompt_ids = vocab.encode(prompt);
        let mut h = vec![0.0f32; self.hidden_dim];
        let mut last_logits = vec![0.0f32; self.vocab_size];

        for &id in &prompt_ids {
            let (h_next, logits, _) = self.step_forward(id, &h);
            h = h_next;
            last_logits = logits;
        }

        let mut output = String::new();
        for _ in 0..max_len {
            let probs = softmax(&last_logits, temp);
            let r = rng.next_f32();
            let mut cdf = 0.0f32;
            let mut next_id = probs.len() - 1;
            for (idx, &p) in probs.iter().enumerate() {
                cdf += p;
                if r <= cdf {
                    next_id = idx;
                    break;
                }
            }

            if next_id == 2 || next_id == 0 {
                break;
            }
            output.push_str(vocab.decode_token(next_id));

            let (h_next, logits, _) = self.step_forward(next_id, &h);
            h = h_next;
            last_logits = logits;
        }
        output
    }

    fn save_bin(&self, vocab: &Vocab, path: &str) -> io::Result<()> {
        let mut f = File::create(path)?;
        f.write_all(b"MLLM")?;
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
            &self.w_z.data,
            &self.u_z.data,
            &self.b_z.data,
            &self.w_r.data,
            &self.u_r.data,
            &self.b_r.data,
            &self.w_n.data,
            &self.u_n.data,
            &self.b_n.data,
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
        if &magic != b"MLLM" {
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
        model.w_z.data = read_vec(&mut f)?;
        model.u_z.data = read_vec(&mut f)?;
        model.b_z.data = read_vec(&mut f)?;
        model.w_r.data = read_vec(&mut f)?;
        model.u_r.data = read_vec(&mut f)?;
        model.b_r.data = read_vec(&mut f)?;
        model.w_n.data = read_vec(&mut f)?;
        model.u_n.data = read_vec(&mut f)?;
        model.b_n.data = read_vec(&mut f)?;
        model.w_out.data = read_vec(&mut f)?;
        model.b_out.data = read_vec(&mut f)?;

        Ok((model, vocab))
    }
}

const EMBEDDED_DATASET: &str = "\
<S>merhaba kanka nasılsın<C>iyiyim kanka senden naber<B>
<S>selam kanka<C>selam kanka hoş geldin<B>
<S>naber kanka<C>iyidir kanka yuvarlanıp gidiyoruz sen nasılsın<B>
<S>günaydın kanka<C>günaydın kanka kahveni içtin mi<B>
<S>iyi geceler kanka<C>iyi geceler kanka tatlı rüyalar<B>
<S>ne yapıyorsun kanka<C>kod yazıyorum kanka senin işler nasıl<B>
<S>bugün hava nasıl<C>güneşli ve güzel kanka tam yürüyüş havası<B>
<S>çok yoruldum kanka<C>biraz dinlen kanka çay koyayım mı<B>
<S>karnım çok aç<C>hadi gidip güzel bir döner yiyelim kanka<B>
<S>kahve içelim mi<C>olur kanka sade mi orta mı içersin<B>
<S>çay var mı<C>taze demledim kanka gel hemen içelim<B>
<S>ders çalışmam lazım<C>telefonu bırak ve odaklan kanka başarırsın<B>
<S>sınav nasıl geçti<C>fena değildi kanka yüksek bekliyorum<B>
<S>rust dili nasıl<C>çok hızlı ve güvenli kanka öğrenmeye değer<B>
<S>yapay zeka zor mu<C>matematiği anlayınca çok keyifli oluyor kanka<B>
<S>kod çalışmıyor kanka<C>sakin ol kanka hatayı satır satır inceleyelim<B>
<S>bugün planın ne<C>akşam arkadaşlarla buluşacağız kanka<B>
<S>film önerir misin<C>bilim kurgu seviyorsan yıldızlararası izle kanka<B>
<S>müzik dinliyor musun<C>evet kanka çalışırken lo-fi açıyorum<B>
<S>canım sıkılıyor<C>gel biraz oyun oynayalım ya da sohbet edelim kanka<B>
<S>spor yapıyor musun<C>haftada üç gün koşuya çıkıyorum kanka<B>
<S>uykum geldi kanka<C>git uyu kanka yarın erken kalkacaksın<B>
<S>param kalmadı<C>bu ay biraz kemer sıkmak lazım kanka<B>
<S>tatil ne zaman<C>az kaldı kanka yazı bekliyoruz<B>
<S>istanbul mu ankara mı<C>ikisinin de ayrı havası var kanka<B>
<S>beşiktaş mı fenerbahçe mi galatasaray mı<C>ben güzel futbolun tarafındayım kanka<B>
<S>adın ne kanka<C>benim adım mini llm kanka senin kankayım<B>
<S>kimsin sen<C>sıfırdan rust ile yazılmış yerli mini dil modeliyim kanka<B>
<S>teşekkür ederim kanka<C>rica ederim kanka her zaman buradayım<B>
<S>eyvallah kanka<C>eyvallah kanka görüşürüz yine<B>
<S>görüşürüz kanka<C>kendine iyi bak kanka hoşça kal<B>
<S>yardım eder misin<C>tabii kanka ne konuda yardım lazım<B>
<S>kafam karıştı<C>anlat kanka beraber çözelim olayı<B>
<S>şaka yapıyorsun<C>yok kanka ciddiyim gerçekten öyle oldu<B>
<S>harikasın kanka<C>sen de öylesin kanka eyvallah<B>
<S>başım ağrıyor<C>su içip biraz ekran başından kalk kanka<B>
<S>oyun oynayalım mı<C>olur kanka hangi oyunu açalım<B>
<S>bilgisayar çok yavaş<C>gereksiz programları kapatıp temizlik yap kanka<B>
<S>kitap okuyor musun<C>evet kanka bu ara bilim ve tarih okuyorum<B>
<S>akşam ne yiyelim<C>mantı ya da pide güzel gider kanka<B>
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

    println!("====================================================");
    println!("  Saf Rust Mini-LLM (Char-Level GRU) Başlatılıyor");
    println!("====================================================");

    let mut rng = Rng::from_time();
    let model_path = "model.bin";
    let mut should_train = true;
    let mut continue_from_saved = false;

    if !train_only && Path::new(model_path).exists() {
        println!("\nDiskte kayıtlı '{}' bulundu.", model_path);
        print!("  [1] Kayıtlı modeli yükle ve doğrudan sohbet et\n  [2] Sıfırdan yeniden eğit\nSeçiminiz (1/2): ");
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
        let mut vocab = Vocab::from_corpus(&corpus);
        let embed_dim = 48;
        let initial_hidden_dim = 144;
        let mut init_rng = Rng::new(42);

        let (mut model, prev_params, prev_h, mode_label, total_steps, lr) = if continue_from_saved {
            if let Ok((mut loaded_m, loaded_v)) = GruModel::load_bin(model_path) {
                if loaded_v.len() == vocab.len() {
                    vocab = loaded_v;
                    let old_p = loaded_m.param_count();
                    let old_h = loaded_m.hidden_dim;
                    // Her gece gizli katmanı +4 nöron büyüt (maksimum 256 nöron)
                    if old_h < 256 {
                        loaded_m.expand_hidden(4, &mut rng);
                        (loaded_m, old_p, old_h, "Gece Büyümesi (+4 Nöron & Fine-Tune)", 1500usize, 0.0015f32)
                    } else {
                        (loaded_m, old_p, old_h, "Gece Eğitimi (Maksimum Kapasite)", 1500usize, 0.0012f32)
                    }
                } else {
                    let m = GruModel::new(vocab.len(), embed_dim, initial_hidden_dim, &mut init_rng);
                    let p = m.param_count();
                    (m, p, initial_hidden_dim, "Yeni Alfabe -> Sıfırdan Eğitim", 3000usize, 0.003f32)
                }
            } else {
                let m = GruModel::new(vocab.len(), embed_dim, initial_hidden_dim, &mut init_rng);
                let p = m.param_count();
                (m, p, initial_hidden_dim, "İlk Kurulum Eğitimi (~100K)", 3000usize, 0.003f32)
            }
        } else {
            let m = GruModel::new(vocab.len(), embed_dim, initial_hidden_dim, &mut init_rng);
            let p = m.param_count();
            (m, p, initial_hidden_dim, "İlk Kurulum Eğitimi (~100K)", 3000usize, 0.003f32)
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
        println!("Alfabe Boyutu (V) : {}", vocab.len());
        println!("Gizli Katman (H)  : {} -> {}", prev_h, model.hidden_dim);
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
            GruModel::load_bin(model_path).expect("model.bin okunamadı");

        let test_q1 = "merhaba kanka nasılsın";
        let test_a1 = loaded_model.generate(&loaded_vocab, &format!("<S>{}<C>", test_q1), 0.4, 100, &mut rng);
        let test_q2 = "rust dili nasıl";
        let test_a2 = loaded_model.generate(&loaded_vocab, &format!("<S>{}<C>", test_q2), 0.4, 100, &mut rng);

        let status_text = format!(
            "MODE=\"{}\"\nSOURCE=\"{}\"\nSAMPLES={}\nVOCAB={}\nPREV_H={}\nNEW_H={}\nPREV_PARAMS={}\nPARAMS={}\nADDED_PARAMS={}\nSTEPS={}\nLOSS={:.4}\nQ1=\"{}\"\nA1=\"{}\"\nQ2=\"{}\"\nA2=\"{}\"\n",
            mode_label,
            source_name,
            samples.len(),
            loaded_vocab.len(),
            prev_h,
            loaded_model.hidden_dim,
            prev_params,
            loaded_model.param_count(),
            added_params,
            total_steps,
            last_avg_loss,
            test_q1,
            test_a1,
            test_q2,
            test_a2
        );
        let _ = std::fs::write("status.txt", &status_text);

        if let Ok(pages_url) = env::var("PAGES_URL") {
            let now_tr = env::var("NOW_TR").unwrap_or_else(|_| "Güncel".to_string());
            let readme_content = format!(
                "# Saf Rust Mini-LLM (Her Gece Büyüyen Yapay Zeka)\n\nHarici hiçbir kütüphane (`Cargo.toml` / crate) olmadan sıfırdan yazılmış Türkçe Char-Level GRU dil modeli. İlk kurulumda **~100.000 parametre** ile başlar; her commit'te ve her gece otomatik olarak uyanıp gizli katmanını **+4 nöron** büyütür, `model.bin` dosyasını yeniden eğitir, bu `README.md` dosyasını anlık verilerle günceller ve canlı sohbet arayüzünü yayınlar.\n\n## Canlı Sohbet (GitHub Pages)\n- **Web Arayüzü:** [{pages_url}]({pages_url})\n\n## Anlık Model Durumu\n| Özellik | Değer |\n| :--- | :--- |\n| **Son Güncelleme** | `{now_tr}` |\n| **Eğitim Modu** | {mode_label} |\n| **Toplam Parametre** | **{params}** (Önceki: {prev_params}, Eklenen: +{added_params}) |\n| **Gizli Katman (Nöron)** | {prev_h} → **{new_h}** nöron |\n| **Alfabe Boyutu (V)** | {vocab_len} karakter (Türkçe dahil) |\n| **Veri Kaynağı** | `{source_name}` ({samples_len} örnek) |\n| **Son Tur Adımı** | {total_steps} adım |\n| **Son Ortalama Loss** | `{loss:.4}` |\n\n## Anlık Örnek Çıktılar\n- **Sen:** `{test_q1}`  \n  **Kanka:** `{test_a1}`\n- **Sen:** `{test_q2}`  \n  **Kanka:** `{test_a2}`\n\n## Mobil Kullanım (3 Adım)\n1. **Settings → Pages → Build and deployment → Source** ayarını **GitHub Actions** yapın (ilk yüklemede otomatik çalışır).\n2. Veri setini büyütmek için mobilden `sohbet.txt` dosyasını düzenleyip commit atın (her commit'te model ve `README.md` yenilenir).\n3. Her gece **03:00 (TRT)**'te GitHub Actions otomatik çalışır ve nöron/parametre sayısını artırır.\n",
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
            "Doğrulama: '{}' diskten başarıyla tekrar okundu ({} parametre).\n",
            model_path,
            loaded_model.param_count()
        );
        (loaded_model, loaded_vocab)
    } else {
        let (loaded_model, loaded_vocab) =
            GruModel::load_bin(model_path).expect("model.bin okunamadı");
        println!(
            "\n'{}' yüklendi ({} parametre, V={}).",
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
    println!("====================================================");
    println!("  Kanka ile Sohbet Başladı! (Mevcut Temperature: {:.2})", temperature);
    println!("  Komutlar: '/temp 0.8' (yaratıcılık), '/cikis' (çıkış)");
    println!("====================================================\n");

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

        let prompt = format!("<S>{}<C>", trimmed.to_lowercase());
        let reply = model.generate(&vocab, &prompt, temperature, 150, &mut rng);
        println!("Kanka: {}\n", reply);
    }
}

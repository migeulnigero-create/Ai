use std::collections::HashMap;
use std::slice;
use std::sync::Mutex;

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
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
}

struct Vocab {
    tokens: Vec<String>,
    token_to_id: HashMap<String, usize>,
}

impl Vocab {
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

struct GruModel {
    vocab_size: usize,
    embed_dim: usize,
    hidden_dim: usize,
    emb: Vec<f32>,
    w_z: Vec<f32>,
    u_z: Vec<f32>,
    b_z: Vec<f32>,
    w_r: Vec<f32>,
    u_r: Vec<f32>,
    b_r: Vec<f32>,
    w_n: Vec<f32>,
    u_n: Vec<f32>,
    b_n: Vec<f32>,
    w_out: Vec<f32>,
    b_out: Vec<f32>,
}

impl GruModel {
    fn param_count(&self) -> usize {
        self.emb.len()
            + self.w_z.len()
            + self.u_z.len()
            + self.b_z.len()
            + self.w_r.len()
            + self.u_r.len()
            + self.b_r.len()
            + self.w_n.len()
            + self.u_n.len()
            + self.b_n.len()
            + self.w_out.len()
            + self.b_out.len()
    }

    fn step_forward(&self, x_id: usize, h_prev: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let e_dim = self.embed_dim;
        let h_dim = self.hidden_dim;
        let e_vec = &self.emb[x_id * e_dim..(x_id + 1) * e_dim];

        let mut az = self.b_z.clone();
        mat_vec_mul_add(e_vec, &self.w_z, &mut az);
        mat_vec_mul_add(h_prev, &self.u_z, &mut az);
        let z: Vec<f32> = az.into_iter().map(sigmoid).collect();

        let mut ar = self.b_r.clone();
        mat_vec_mul_add(e_vec, &self.w_r, &mut ar);
        mat_vec_mul_add(h_prev, &self.u_r, &mut ar);
        let r: Vec<f32> = ar.into_iter().map(sigmoid).collect();

        let mut r_h = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            r_h[i] = r[i] * h_prev[i];
        }
        let mut an = self.b_n.clone();
        mat_vec_mul_add(e_vec, &self.w_n, &mut an);
        mat_vec_mul_add(&r_h, &self.u_n, &mut an);
        let h_tilde: Vec<f32> = an.into_iter().map(|v| v.tanh()).collect();

        let mut h_next = vec![0.0f32; h_dim];
        for i in 0..h_dim {
            h_next[i] = (1.0 - z[i]) * h_prev[i] + z[i] * h_tilde[i];
        }

        let mut logits = self.b_out.clone();
        mat_vec_mul_add(&h_next, &self.w_out, &mut logits);
        (h_next, logits)
    }

    fn generate(&self, vocab: &Vocab, prompt: &str, temp: f32, max_len: usize, rng: &mut Rng) -> String {
        let prompt_ids = vocab.encode(prompt);
        let mut h = vec![0.0f32; self.hidden_dim];
        let mut last_logits = vec![0.0f32; self.vocab_size];

        for &id in &prompt_ids {
            let (h_next, logits) = self.step_forward(id, &h);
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

            let (h_next, logits) = self.step_forward(next_id, &h);
            h = h_next;
            last_logits = logits;
        }
        output
    }

    fn from_bytes(bytes: &[u8]) -> Option<(Self, Vocab)> {
        if bytes.len() < 8 || &bytes[0..4] != b"MLLM" {
            return None;
        }
        let mut pos = 4usize;

        let read_u32 = |p: &mut usize| -> Option<u32> {
            if *p + 4 > bytes.len() {
                return None;
            }
            let val = u32::from_le_bytes([bytes[*p], bytes[*p + 1], bytes[*p + 2], bytes[*p + 3]]);
            *p += 4;
            Some(val)
        };

        let vocab_len = read_u32(&mut pos)? as usize;
        let mut tokens = Vec::with_capacity(vocab_len);
        let mut token_to_id = HashMap::new();
        for idx in 0..vocab_len {
            let len = read_u32(&mut pos)? as usize;
            if pos + len > bytes.len() {
                return None;
            }
            let s = std::str::from_utf8(&bytes[pos..pos + len]).ok()?.to_string();
            pos += len;
            token_to_id.insert(s.clone(), idx);
            tokens.push(s);
        }
        let vocab = Vocab { tokens, token_to_id };

        let embed_dim = read_u32(&mut pos)? as usize;
        let hidden_dim = read_u32(&mut pos)? as usize;

        let read_vec = |p: &mut usize| -> Option<Vec<f32>> {
            let len = read_u32(p)? as usize;
            let byte_len = len * 4;
            if *p + byte_len > bytes.len() {
                return None;
            }
            let mut out = Vec::with_capacity(len);
            for chunk in bytes[*p..*p + byte_len].chunks_exact(4) {
                out.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
            }
            *p += byte_len;
            Some(out)
        };

        let model = Self {
            vocab_size: vocab_len,
            embed_dim,
            hidden_dim,
            emb: read_vec(&mut pos)?,
            w_z: read_vec(&mut pos)?,
            u_z: read_vec(&mut pos)?,
            b_z: read_vec(&mut pos)?,
            w_r: read_vec(&mut pos)?,
            u_r: read_vec(&mut pos)?,
            b_r: read_vec(&mut pos)?,
            w_n: read_vec(&mut pos)?,
            u_n: read_vec(&mut pos)?,
            b_n: read_vec(&mut pos)?,
            w_out: read_vec(&mut pos)?,
            b_out: read_vec(&mut pos)?,
        };

        Some((model, vocab))
    }
}

struct WasmState {
    model: GruModel,
    vocab: Vocab,
}

static STATE: Mutex<Option<WasmState>> = Mutex::new(None);

#[no_mangle]
pub extern "C" fn wasm_alloc(size: usize) -> *mut u8 {
    let mut buf = Vec::with_capacity(size);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn wasm_dealloc(ptr: *mut u8, size: usize) {
    unsafe {
        let _ = Vec::from_raw_parts(ptr, 0, size);
    }
}

#[no_mangle]
pub extern "C" fn load_model_bin(ptr: *const u8, len: usize) -> i32 {
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    match GruModel::from_bytes(bytes) {
        Some((model, vocab)) => {
            let count = model.param_count() as i32;
            let mut guard = STATE.lock().unwrap();
            *guard = Some(WasmState { model, vocab });
            count
        }
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn get_vocab_size() -> usize {
    let guard = STATE.lock().unwrap();
    guard.as_ref().map(|s| s.vocab.tokens.len()).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn generate_reply(
    prompt_ptr: *const u8,
    prompt_len: usize,
    temp: f32,
    seed: u32,
    out_ptr: *mut u8,
    out_max: usize,
) -> usize {
    let prompt_bytes = unsafe { slice::from_raw_parts(prompt_ptr, prompt_len) };
    let prompt_str = std::str::from_utf8(prompt_bytes).unwrap_or("");
    let full_prompt = format!("<S>{}<C>", prompt_str.to_lowercase());

    let guard = STATE.lock().unwrap();
    if let Some(state) = guard.as_ref() {
        let mut rng = Rng::new(seed as u64 ^ 0x9E3779B97F4A7C15);
        let reply = state.model.generate(&state.vocab, &full_prompt, temp, 150, &mut rng);
        let reply_bytes = reply.as_bytes();
        let copy_len = reply_bytes.len().min(out_max);
        unsafe {
            std::ptr::copy_nonoverlapping(reply_bytes.as_ptr(), out_ptr, copy_len);
        }
        copy_len
    } else {
        0
    }
}

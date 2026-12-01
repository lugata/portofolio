let llmInstance = null;
let initPromise = null;
let activeKey = null;

async function ensureMicroLm(jsUrl, wasmUrl, passagesTsv) {
  const key = `${jsUrl}|${wasmUrl}`;
  if (llmInstance && activeKey === key) {
    return llmInstance;
  }
  if (initPromise && activeKey === key) {
    return initPromise;
  }

  activeKey = key;
  initPromise = (async () => {
    self.postMessage({ type: 'progress', label: 'Loading Rust WASM Micro-LM...' });
    const mod = await import(jsUrl);
    await mod.default({ module_or_path: wasmUrl });
    const instance = new mod.LugataMicroLm(passagesTsv || '');
    llmInstance = instance;
    self.postMessage({ type: 'ready' });
    return instance;
  })();

  try {
    return await initPromise;
  } catch (err) {
    initPromise = null;
    activeKey = null;
    throw err;
  }
}

self.onmessage = async (event) => {
  const msg = event.data || {};
  const { type, id, jsUrl, wasmUrl, passagesTsv, question } = msg;

  try {
    if (type === 'init') {
      await ensureMicroLm(jsUrl, wasmUrl, passagesTsv);
      return;
    }

    if (type === 'reset') {
      if (llmInstance) llmInstance.reset();
      return;
    }

    if (type === 'generate') {
      const llm = await ensureMicroLm(jsUrl, wasmUrl, passagesTsv);
      const finalText = llm.generate(question || '', (token) => {
        self.postMessage({ type: 'token', id, token });
      });
      self.postMessage({ type: 'done', id, text: finalText || '' });
    }
  } catch (err) {
    self.postMessage({
      type: 'error',
      id,
      message: String(err?.message || err || 'Rust WASM Micro-LM failed'),
    });
  }
};

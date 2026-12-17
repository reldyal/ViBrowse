class I18n {
  constructor() {
    this.locale = 'id';
    this.translations = {};
    this.fallback = {};
  }

  async init(targetLang = null) {
    if (!window.__TAURI__) return;
    const { invoke } = window.__TAURI__.core;

    this.locale = targetLang || (await invoke('get_current_language'));

    if (Object.keys(this.fallback).length === 0) {
      this.fallback = await invoke('get_translations', { lang: 'en' });
    }

    this.translations = await invoke('get_translations', { lang: this.locale });

    if (targetLang) {
      await invoke('set_language', { lang: targetLang });
    }

    this.applyToDOM();
    this.syncSelectElement();

    // Render ulang komponen dinamis app.js (Settings, Tabs, Download Manager, dll.)
    if (typeof window.renderAll === 'function') {
      window.renderAll();
    }
  }

  t(key, params = {}) {
    let text = this.translations[key] || this.fallback[key] || key;
    for (const [k, v] of Object.entries(params)) {
      text = text.replaceAll(`{${k}}`, v);
    }
    return text;
  }

  applyToDOM(root = document) {
    root.querySelectorAll('[data-i18n]').forEach((el) => {
      el.textContent = this.t(el.getAttribute('data-i18n'));
    });
    root.querySelectorAll('[data-i18n-placeholder]').forEach((el) => {
      el.setAttribute('placeholder', this.t(el.getAttribute('data-i18n-placeholder')));
    });
    root.querySelectorAll('[data-i18n-title]').forEach((el) => {
      el.setAttribute('title', this.t(el.getAttribute('data-i18n-title')));
    });
  }

  async populateDropdown(selectId = 'settings-lang-select') {
    const select = document.getElementById(selectId);
    if (!select || !window.__TAURI__) return;

    const { invoke } = window.__TAURI__.core;
    const languages = await invoke('get_available_languages');

    select.innerHTML = '';
    for (const lang of languages) {
      const opt = document.createElement('option');
      opt.value = lang.code;
      opt.textContent = lang.name;
      if (lang.code === this.locale) opt.selected = true;
      select.appendChild(opt);
    }

    select.onchange = (e) => this.init(e.target.value);
  }

  syncSelectElement(selectId = 'settings-lang-select') {
    const select = document.getElementById(selectId);
    if (select) select.value = this.locale;
  }
}

window.i18n = new I18n();

window.addEventListener('DOMContentLoaded', async () => {
  await window.i18n.init();

  if (window.__TAURI__) {
    window.__TAURI__.event.listen('language-changed', (event) => {
      if (window.i18n.locale !== event.payload) {
        window.i18n.init(null);
      }
    });
  }
});
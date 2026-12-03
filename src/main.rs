use leptos::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlElement, Url, UrlSearchParams};

const EMAIL: &str = "habibimron1508@gmail.com";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Id,
    En,
}

impl Lang {
    fn code(self) -> &'static str {
        match self {
            Lang::Id => "id",
            Lang::En => "en",
        }
    }
}

#[derive(Clone, Copy)]
struct Copy {
    skip: &'static str,
    nav_services: &'static str,
    nav_stack: &'static str,
    nav_approach: &'static str,
    nav_contact: &'static str,
    hero_title_html: &'static str,
    hero_p1_html: &'static str,
    hero_p2_html: &'static str,
    hero_cta_email: &'static str,
    hero_cta_services: &'static str,
    trust_response: &'static str,
    card_header: &'static str,
    card_badge: &'static str,
    card1_t: &'static str,
    card1_d: &'static str,
    card2_t: &'static str,
    card2_d: &'static str,
    card3_t: &'static str,
    card3_d: &'static str,
    srv_eyebrow: &'static str,
    srv_heading: &'static str,
    srv_sub: &'static str,
    srv1_t: &'static str,
    srv1_d: &'static str,
    srv2_t: &'static str,
    srv2_d: &'static str,
    srv3_t: &'static str,
    srv3_d: &'static str,
    tag_opt: &'static str,
    tag_mig: &'static str,
    srv_cta_text: &'static str,
    srv_cta_btn: &'static str,
    tech_eyebrow: &'static str,
    tech_heading: &'static str,
    tech_note: &'static str,
    grp_platform: &'static str,
    grp_ai: &'static str,
    tag_cms: &'static str,
    tag_ecom: &'static str,
    tag_php: &'static str,
    tag_ai1: &'static str,
    tag_ai2: &'static str,
    tag_ai3: &'static str,
    app_eyebrow: &'static str,
    app_heading: &'static str,
    a1_t: &'static str,
    a1_d: &'static str,
    a2_t: &'static str,
    a2_d: &'static str,
    a3_t: &'static str,
    a3_d: &'static str,
    a4_t: &'static str,
    a4_d: &'static str,
    p1_t: &'static str,
    p1_d: &'static str,
    p2_t: &'static str,
    p2_d: &'static str,
    p3_t: &'static str,
    p3_d: &'static str,
    cnt_eyebrow: &'static str,
    cnt_title: &'static str,
    cnt_desc_html: &'static str,
    cnt_btn_email: &'static str,
    cnt_btn_copy: &'static str,
    cnt_alt: &'static str,
    footer_left: &'static str,
    toast: &'static str,
    subject: &'static str,
    title: &'static str,
}

fn copy_for(lang: Lang) -> Copy {
    match lang {
        Lang::Id => Copy {
            skip: "Langsung ke konten utama",
            nav_services: "Layanan",
            nav_stack: "Teknologi",
            nav_approach: "Cara Kerja",
            nav_contact: "Kontak",
            hero_title_html: "Membangun dan memperbaiki situs web yang andal, <em>efisien, dan tepat sasaran.</em>",
            hero_p1_html: "Halo, saya <b>Habib Nugroho</b>, programmer dan praktisi IT dari Indonesia. Saya membuat dan mengelola situs berbasis <b>WordPress, Shopify, dan Laravel</b>.",
            hero_p2_html: "Dengan <b>Claude, ChatGPT, dan Gemini</b> yang saya arahkan sendiri, saya juga bisa membangun website atau web app dengan bahasa dan stack lain sesuai kebutuhan Anda.",
            hero_cta_email: "Diskusi via Email",
            hero_cta_services: "Lihat Layanan",
            trust_response: "Respons < 24 jam",
            card_header: "Ringkasan Keahlian",
            card_badge: "Siap membantu",
            card1_t: "WordPress, Shopify & Laravel",
            card1_d: "Website bisnis, toko online, hingga sistem web kustom.",
            card2_t: "Web & app fleksibel",
            card2_d: "Stack teknologi menyesuaikan kebutuhan proyek Anda.",
            card3_t: "Perbaikan & solusi IT",
            card3_d: "Troubleshooting, optimasi kecepatan, dan dukungan IT.",
            srv_eyebrow: "Layanan Utama",
            srv_heading: "Pembuatan dan perbaikan situs untuk berbagai kebutuhan",
            srv_sub: "Mulai dari nol atau merapikan sistem yang sudah berjalan, hasilnya harus stabil dan mudah dipakai.",
            srv1_t: "WordPress, Shopify & Laravel",
            srv1_d: "Website profil usaha, toko online siap jualan, hingga aplikasi web kustom berbasis Laravel dengan struktur rapi dan panel admin yang mudah Anda kelola.",
            srv2_t: "Website & web app fleksibel",
            srv2_d: "Keahlian coding saya digabung dengan Claude, ChatGPT, dan Gemini untuk membangun situs atau web app dengan stack apa pun sesuai spesifikasi Anda.",
            srv3_t: "Perbaikan situs & bantuan IT",
            srv3_d: "Website error, bug tampilan, loading lambat, pindah hosting atau domain, dan kendala IT harian, dengan solusi cepat dan biaya terjangkau.",
            tag_opt: "Optimasi",
            tag_mig: "Migrasi",
            srv_cta_text: "Butuh yang tidak tercantum di atas?",
            srv_cta_btn: "Ceritakan kebutuhan Anda",
            tech_eyebrow: "Platform & AI",
            tech_heading: "Perangkat yang saya pakai setiap hari",
            tech_note: "Fondasi pemrograman yang kuat, dibantu AI modern.",
            grp_platform: "Platform",
            grp_ai: "Asisten AI",
            tag_cms: "CMS & tema kustom",
            tag_ecom: "Toko online & Liquid",
            tag_php: "Aplikasi web PHP",
            tag_ai1: "Kode & arsitektur",
            tag_ai2: "Logika & debugging",
            tag_ai3: "Riset & lintas stack",
            app_eyebrow: "Cara Kerja",
            app_heading: "Mengapa bekerja dengan saya?",
            a1_t: "Solusi yang tepat guna",
            a1_d: "Saya analisis kebutuhan Anda dulu, lalu rekomendasikan teknologi yang pas. Tidak berlebihan.",
            a2_t: "Fleksibel dengan bantuan AI",
            a2_d: "Claude, ChatGPT, dan Gemini mempercepat pengerjaan. AI dan stack bisa disesuaikan dengan preferensi Anda.",
            a3_t: "Harga terjangkau",
            a3_d: "Alur kerja efisien menjaga biaya pembuatan dan perbaikan situs tetap ramah untuk personal maupun UMKM.",
            a4_t: "Komunikasi mudah dipahami",
            a4_d: "Progres dijelaskan dengan bahasa biasa, dari tahap awal sampai website online.",
            p1_t: "Konsultasi & analisis",
            p1_d: "Memahami kebutuhan, mengevaluasi situs yang ada, dan merencanakan solusi.",
            p2_t: "Pengembangan cepat",
            p2_d: "Membangun dengan coding berbantuan AI, review kode, dan praktik modern.",
            p3_t: "Testing & launch",
            p3_d: "QA menyeluruh, optimasi performa, dan deploy dengan dukungan setelah launch.",
            cnt_eyebrow: "Mulai Konsultasi",
            cnt_title: "Punya rencana membuat situs, atau ada kendala IT?",
            cnt_desc_html: "Situs baru, situs bermasalah, atau kebutuhan IT lain: tulis ke <b>habibimron1508@gmail.com</b>. Saya bantu cari solusi yang tepat dengan harga terjangkau.",
            cnt_btn_email: "Kirim email",
            cnt_btn_copy: "Salin alamat email",
            cnt_alt: "Atau lewat:",
            footer_left: "Habib Nugroho — Web Developer & Praktisi IT Indonesia",
            toast: "Alamat email disalin.",
            subject: "Konsultasi Website / IT",
            title: "Habib Nugroho — Web Developer & Praktisi IT Indonesia",
        },
        Lang::En => Copy {
            skip: "Skip to main content",
            nav_services: "Services",
            nav_stack: "Tech Stack",
            nav_approach: "Approach",
            nav_contact: "Contact",
            hero_title_html: "Building and fixing websites that are reliable, <em>efficient, and built to purpose.</em>",
            hero_p1_html: "Hi, I am <b>Habib Nugroho</b>, a programmer and IT practitioner in Indonesia. I build and manage websites on <b>WordPress, Shopify, and Laravel</b>.",
            hero_p2_html: "With <b>Claude, ChatGPT, and Gemini</b> under my direction, I can also build websites and web apps in other languages and stacks to fit what you need.",
            hero_cta_email: "Discuss via Email",
            hero_cta_services: "See Services",
            trust_response: "Response < 24 hrs",
            card_header: "Expertise Overview",
            card_badge: "Available",
            card1_t: "WordPress, Shopify & Laravel",
            card1_d: "Business sites, online stores, and custom web systems.",
            card2_t: "Flexible web & apps",
            card2_d: "The tech stack follows your project, not the other way round.",
            card3_t: "Fixes & IT solutions",
            card3_d: "Troubleshooting, speed optimization, and IT support.",
            srv_eyebrow: "Core Services",
            srv_heading: "Building and repairing websites for every need",
            srv_sub: "Starting from scratch or tidying a running system, the result should be stable and easy to use.",
            srv1_t: "WordPress, Shopify & Laravel",
            srv1_d: "Company sites, ready-to-sell online stores, and custom Laravel web apps with a clean structure and an admin panel you can manage yourself.",
            srv2_t: "Flexible website & web app",
            srv2_d: "My coding skills combined with Claude, ChatGPT, and Gemini to build sites or web apps on any stack, to your specification.",
            srv3_t: "Site repair & IT support",
            srv3_d: "Broken sites, layout bugs, slow loading, hosting or domain moves, and day-to-day IT problems, solved quickly at a fair price.",
            tag_opt: "Optimization",
            tag_mig: "Migration",
            srv_cta_text: "Need something not listed above?",
            srv_cta_btn: "Tell me what you need",
            tech_eyebrow: "Platforms & AI",
            tech_heading: "Tools I use every day",
            tech_note: "Strong programming fundamentals, backed by modern AI.",
            grp_platform: "Platforms",
            grp_ai: "AI assistants",
            tag_cms: "CMS & custom themes",
            tag_ecom: "E-commerce & Liquid",
            tag_php: "PHP web apps",
            tag_ai1: "Code & architecture",
            tag_ai2: "Logic & debugging",
            tag_ai3: "Research & multi-stack",
            app_eyebrow: "How I Work",
            app_heading: "Why work with me?",
            a1_t: "Right-fit solutions",
            a1_d: "I look at your requirements first, then recommend the technology that fits. No over-engineering.",
            a2_t: "Flexible with AI",
            a2_d: "Claude, ChatGPT, and Gemini speed up the work. I can adapt the AI tools and stack to your preference.",
            a3_t: "Fair pricing",
            a3_d: "An efficient workflow keeps the cost of building and repairing sites friendly for individuals and small businesses.",
            a4_t: "Clear communication",
            a4_d: "Progress explained in plain language, from the first call to a live website.",
            p1_t: "Consultation & analysis",
            p1_d: "Understanding needs, reviewing the existing site, and planning the solution.",
            p2_t: "Rapid development",
            p2_d: "Building with AI-assisted coding, code review, and modern practices.",
            p3_t: "Testing & launch",
            p3_d: "Thorough QA, performance tuning, and deployment with post-launch support.",
            cnt_eyebrow: "Start a Consultation",
            cnt_title: "Planning a new site, or stuck on an IT problem?",
            cnt_desc_html: "A new site, a broken site, or any other IT need: write to <b>habibimron1508@gmail.com</b>. I will help find the right solution at a fair price.",
            cnt_btn_email: "Send an email",
            cnt_btn_copy: "Copy email address",
            cnt_alt: "Or reach me on:",
            footer_left: "Habib Nugroho — Web Developer & IT Practitioner Indonesia",
            toast: "Email address copied.",
            subject: "Website / IT Consultation",
            title: "Habib Nugroho — Web Developer & Praktisi IT Indonesia",
        },
    }
}

fn get_storage_item(key: &str) -> Option<String> {
    let win = web_sys::window()?;
    let storage = win.local_storage().ok().flatten()?;
    storage.get_item(key).ok().flatten()
}

fn set_storage_item(key: &str, val: &str) {
    if let Some(win) = web_sys::window() {
        if let Ok(Some(storage)) = win.local_storage() {
            let _ = storage.set_item(key, val);
        }
    }
}

fn initial_lang() -> Lang {
    if let Some(win) = web_sys::window() {
        if let Ok(search) = win.location().search() {
            if let Ok(params) = UrlSearchParams::new_with_str(&search) {
                if let Some(q) = params.get("lang") {
                    if q == "en" {
                        return Lang::En;
                    }
                    if q == "id" {
                        return Lang::Id;
                    }
                }
            }
        }
    }
    if get_storage_item("lang").as_deref() == Some("en") {
        Lang::En
    } else {
        Lang::Id
    }
}

fn initial_theme() -> &'static str {
    if let Some(t) = get_storage_item("theme") {
        if t == "dark" {
            return "dark";
        }
        if t == "light" {
            return "light";
        }
    }
    if let Some(win) = web_sys::window() {
        if let Ok(Some(mq)) = win.match_media("(prefers-color-scheme: dark)") {
            if mq.matches() {
                return "dark";
            }
        }
    }
    "light"
}

fn encode_mailto_subject(subject: &str) -> String {
    let mut out = String::with_capacity(subject.len() * 2);
    for b in subject.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    format!("mailto:{}?subject={}", EMAIL, out)
}

fn current_year_string() -> String {
    let y = js_sys::Date::new_0().get_full_year();
    y.to_string()
}

#[component]
fn App() -> impl IntoView {
    let (lang, set_lang) = create_signal(initial_lang());
    let (theme, set_theme) = create_signal(initial_theme());
    let (menu_open, set_menu_open) = create_signal(false);
    let (toast_visible, set_toast_visible) = create_signal(false);
    let year = current_year_string();

    let sync_document_state = move |l: Lang, t: &str| {
        if let Some(win) = web_sys::window() {
            let doc = win.document();
            if let Some(d) = doc {
                if let Some(el) = d.document_element() {
                    let _ = el.set_attribute("lang", l.code());
                    let _ = el.set_attribute("data-theme", t);
                }
                d.set_title(copy_for(l).title);
            }
        }
        set_storage_item("lang", l.code());
        set_storage_item("theme", t);
    };

    create_effect(move |_| {
        sync_document_state(lang.get(), theme.get());
    });

    let switch_lang = move |target: Lang| {
        set_lang.set(target);
        if let Some(win) = web_sys::window() {
            if let Ok(href) = win.location().href() {
                if let Ok(url) = Url::new(&href) {
                    let params = url.search_params();
                    params.set("lang", target.code());
                    if let Ok(history) = win.history() {
                        let next_href = url.href();
                        let _ = history.replace_state_with_url(
                            &wasm_bindgen::JsValue::NULL,
                            "",
                            Some(&next_href),
                        );
                    }
                }
            }
        }
    };

    let toggle_theme = move |_| {
        let next = if theme.get() == "dark" { "light" } else { "dark" };
        set_theme.set(next);
    };

    let copy_email = move |_| {
        set_toast_visible.set(true);
        spawn_local(async move {
            if let Some(win) = web_sys::window() {
                let clipboard = win.navigator().clipboard();
                let _ = wasm_bindgen_futures::JsFuture::from(clipboard.write_text(EMAIL)).await;
            }
            gloo_timers::future::TimeoutFuture::new(2400).await;
            set_toast_visible.set(false);
        });
    };

    let c = move || copy_for(lang.get());
    let mailto_href = move || encode_mailto_subject(c().subject);

    view! {
        <>
        <a class="skip" href="#main">{move || c().skip}</a>

        <header>
         <div class="wrap">
          <div class="bar">
           <a class="logo" href="#top" aria-label="Habib Nugroho">
            <span class="logo-mark">"HN"</span>
            <span>"Habib Nugroho"</span>
           </a>
           <nav aria-label="Utama">
            <ul>
             <li><a href="#layanan">{move || c().nav_services}</a></li>
             <li><a href="#keahlian">{move || c().nav_stack}</a></li>
             <li><a href="#pendekatan">{move || c().nav_approach}</a></li>
             <li><a href="#kontak">{move || c().nav_contact}</a></li>
            </ul>
           </nav>
           <div class="tools">
            <div class="seg" role="group" aria-label="Bahasa / Language">
             <a
              href="?lang=id"
              aria-current=move || if lang.get() == Lang::Id { "true" } else { "false" }
              on:click=move |ev| { ev.prevent_default(); switch_lang(Lang::Id); }
             >"ID"</a>
             <a
              href="?lang=en"
              aria-current=move || if lang.get() == Lang::En { "true" } else { "false" }
              on:click=move |ev| { ev.prevent_default(); switch_lang(Lang::En); }
             >"EN"</a>
            </div>
            <button class="icon-btn" id="theme-toggle" type="button" aria-label="Ganti tema" on:click=toggle_theme>
             <svg class="moon" viewBox="0 0 24 24"><path d="M20 15A8 8 0 0 1 9 4a8 8 0 1 0 11 11z"/></svg>
             <svg class="sun" viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></svg>
            </button>
            <button
             class="icon-btn menu-btn"
             id="menu-btn"
             type="button"
             aria-label="Menu"
             aria-expanded=move || menu_open.get().to_string()
             aria-controls="menu"
             on:click=move |_| set_menu_open.update(|o| *o = !*o)
            >
             <svg viewBox="0 0 24 24"><path d="M4 7h16M4 12h16M4 17h16"/></svg>
            </button>
           </div>
          </div>
          <div id="menu" class:open=move || menu_open.get() on:click=move |ev| {
              if let Some(target) = ev.target() {
                  if let Ok(el) = target.dyn_into::<HtmlElement>() {
                      if el.tag_name().eq_ignore_ascii_case("A") {
                          set_menu_open.set(false);
                      }
                  }
              }
          }>
           <a href="#layanan">{move || c().nav_services}</a>
           <a href="#keahlian">{move || c().nav_stack}</a>
           <a href="#pendekatan">{move || c().nav_approach}</a>
           <a href="#kontak">{move || c().nav_contact}</a>
          </div>
         </div>
        </header>

        <main id="main">
        <section class="hero" id="top">
         <div class="wrap hero-grid">
          <div>
           <h1 inner_html=move || c().hero_title_html></h1>
           <p class="lead" inner_html=move || c().hero_p1_html></p>
           <p class="copy muted" inner_html=move || c().hero_p2_html></p>
           <div class="cta">
            <a class="btn btn-primary" id="hero-email-btn" href=mailto_href>{move || c().hero_cta_email}</a>
            <a class="btn btn-secondary" href="#layanan">{move || c().hero_cta_services}</a>
           </div>
           <p class="meta"><span class="tick" aria-hidden="true">"✓"</span><span>{move || c().trust_response}</span></p>
          </div>
          <aside class="panel" aria-labelledby="panel-title">
           <div class="panel-head">
            <h2 id="panel-title" class="eyebrow" style="margin:0">{move || c().card_header}</h2>
            <span class="small muted">{move || c().card_badge}</span>
           </div>
           <div class="row"><b>{move || c().card1_t}</b><span class="small muted">{move || c().card1_d}</span></div>
           <div class="row"><b>{move || c().card2_t}</b><span class="small muted">{move || c().card2_d}</span></div>
           <div class="row"><b>{move || c().card3_t}</b><span class="small muted">{move || c().card3_d}</span></div>
          </aside>
         </div>
        </section>

        <section class="block" id="layanan">
         <div class="wrap">
          <div class="head">
           <p class="eyebrow">{move || c().srv_eyebrow}</p>
           <h2>{move || c().srv_heading}</h2>
           <p class="muted">{move || c().srv_sub}</p>
          </div>
          <article class="svc">
           <span class="no">"01"</span>
           <h3>{move || c().srv1_t}</h3>
           <div>
            <p class="muted">{move || c().srv1_d}</p>
            <div class="tags"><span class="tag">"WordPress"</span><span class="tag">"Shopify"</span><span class="tag">"Laravel"</span></div>
           </div>
          </article>
          <article class="svc">
           <span class="no">"02"</span>
           <h3>{move || c().srv2_t}</h3>
           <div>
            <p class="muted">{move || c().srv2_d}</p>
            <div class="tags"><span class="tag">"AI"</span><span class="tag">"Multi-stack"</span><span class="tag">"Custom"</span></div>
           </div>
          </article>
          <article class="svc">
           <span class="no">"03"</span>
           <h3>{move || c().srv3_t}</h3>
           <div>
            <p class="muted">{move || c().srv3_d}</p>
            <div class="tags"><span class="tag">"Fix bug"</span><span class="tag">{move || c().tag_opt}</span><span class="tag">{move || c().tag_mig}</span></div>
           </div>
          </article>
          <div class="after">
           <span class="muted">{move || c().srv_cta_text}</span>
           <a class="btn btn-secondary" href="#kontak">{move || c().srv_cta_btn}</a>
          </div>
         </div>
        </section>

        <section class="block" id="keahlian">
         <div class="wrap">
          <div class="head">
           <p class="eyebrow">{move || c().tech_eyebrow}</p>
           <h2>{move || c().tech_heading}</h2>
           <p class="muted">{move || c().tech_note}</p>
          </div>
          <div class="stack">
           <div>
            <h3>{move || c().grp_platform}</h3>
            <dl>
             <div class="item"><dt>"WordPress"</dt><dd>{move || c().tag_cms}</dd></div>
             <div class="item"><dt>"Shopify"</dt><dd>{move || c().tag_ecom}</dd></div>
             <div class="item"><dt>"Laravel"</dt><dd>{move || c().tag_php}</dd></div>
            </dl>
           </div>
           <div>
            <h3>{move || c().grp_ai}</h3>
            <dl>
             <div class="item"><dt>"Claude"</dt><dd>{move || c().tag_ai1}</dd></div>
             <div class="item"><dt>"ChatGPT"</dt><dd>{move || c().tag_ai2}</dd></div>
             <div class="item"><dt>"Gemini"</dt><dd>{move || c().tag_ai3}</dd></div>
            </dl>
           </div>
          </div>
          <div class="tags" style="margin-top:var(--s6)">
           <span class="tag">"HTML/CSS"</span><span class="tag">"JavaScript"</span><span class="tag">"TypeScript"</span><span class="tag">"Tailwind"</span><span class="tag">"Git"</span><span class="tag">"Docker"</span><span class="tag">"REST API"</span><span class="tag">"MySQL"</span>
          </div>
         </div>
        </section>

        <section class="block" id="pendekatan">
         <div class="wrap">
          <div class="head">
           <p class="eyebrow">{move || c().app_eyebrow}</p>
           <h2>{move || c().app_heading}</h2>
          </div>
          <div class="why">
           <div><span class="no">"01"</span><h3>{move || c().a1_t}</h3><p class="muted">{move || c().a1_d}</p></div>
           <div><span class="no">"02"</span><h3>{move || c().a2_t}</h3><p class="muted">{move || c().a2_d}</p></div>
           <div><span class="no">"03"</span><h3>{move || c().a3_t}</h3><p class="muted">{move || c().a3_d}</p></div>
           <div><span class="no">"04"</span><h3>{move || c().a4_t}</h3><p class="muted">{move || c().a4_d}</p></div>
          </div>
          <ol class="steps">
           <li><span class="no">"01"</span><h3>{move || c().p1_t}</h3><p class="muted">{move || c().p1_d}</p></li>
           <li><span class="no">"02"</span><h3>{move || c().p2_t}</h3><p class="muted">{move || c().p2_d}</p></li>
           <li><span class="no">"03"</span><h3>{move || c().p3_t}</h3><p class="muted">{move || c().p3_d}</p></li>
          </ol>
         </div>
        </section>

        <section class="block" id="kontak">
         <div class="wrap">
          <div class="contact">
           <p class="eyebrow">{move || c().cnt_eyebrow}</p>
           <h2>{move || c().cnt_title}</h2>
           <p class="lead muted" inner_html=move || c().cnt_desc_html></p>
           <div class="btns">
            <a class="btn btn-primary" id="direct-email-btn" href=mailto_href>{move || c().cnt_btn_email}</a>
            <button class="btn btn-secondary" id="copy-email-btn" type="button" on:click=copy_email>{move || c().cnt_btn_copy}</button>
           </div>
           <div class="alt">
            <p class="small muted">{move || c().cnt_alt}</p>
            <div class="links">
             <a href="https://github.com/habibimroncn" target="_blank" rel="noopener noreferrer">"GitHub"</a>
             <a href="https://www.linkedin.com/in/habib-nugroho/?locale=en" target="_blank" rel="noopener noreferrer">"LinkedIn"</a>
            </div>
           </div>
          </div>
         </div>
        </section>
        </main>

        <footer>
         <div class="wrap foot">
          <span>{move || c().footer_left}</span>
          <span>"© " {year} " Habib Nugroho"</span>
          <nav aria-label="Footer">
           <a href="#layanan">{move || c().nav_services}</a>
           <a href="#keahlian">{move || c().nav_stack}</a>
           <a href="#kontak">{move || c().nav_contact}</a>
          </nav>
         </div>
        </footer>

        <div id="toast" role="status" aria-live="polite" class:show=move || toast_visible.get()>
         {move || c().toast}
        </div>
        </>
    }
}

fn main() {
    let win = web_sys::window().expect("no window");
    let doc = win.document().expect("no document");
    let mount = doc.get_element_by_id("root").expect("no #root element");
    mount_to(mount.unchecked_into(), || view! { <App /> });
}
// Editorial Root Login Gate rendered on `GET /manage` when unauthenticated via Proa `html_sync!`.

use proa::{html_sync, render_to_string};

use crate::layouts::base_layout_with_copy;
use crate::models::SiteCopy;
use crate::pages::manage::INPUT_CLS;

pub fn render_root_login_body() -> String {
    let user_cls = format!("{INPUT_CLS} font-mono font-semibold");
    let pass_cls = format!("{INPUT_CLS} font-mono");
    render_to_string(html_sync! {
        <section class="min-h-[76vh] flex items-center justify-center px-5 pt-28 pb-20 font-sans">
            <div class="w-full max-w-[400px] rounded-2xl border border-black/12 dark:border-white/15 bg-white dark:bg-[#111114] p-7 sm:p-8 shadow-[0_24px_60px_-20px_rgba(0,0,0,0.2)] dark:shadow-[0_24px_60px_-20px_rgba(0,0,0,0.85)] space-y-6">
                <div class="space-y-2">
                    <span class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full bg-black/[0.06] dark:bg-white/[0.08] text-[10px] font-mono uppercase tracking-[0.16em] text-neutral-600 dark:text-neutral-400">
                        <span class="w-1.5 h-1.5 rounded-full bg-neutral-950 dark:bg-white"></span>
                        "Root Access Only"
                    </span>
                    <h1 class="text-2xl sm:text-3xl font-bold tracking-[-0.03em] text-neutral-950 dark:text-white leading-tight">
                        "Sign in as root"
                    </h1>
                    <p class="text-xs text-neutral-600 dark:text-neutral-400 leading-relaxed">
                        "Authenticate with the `root` account to manage softcoded animations, texts, tabs, images, and portfolio records."
                    </p>
                </div>
                <form
                    id="root-login-form"
                    onsubmit="handleRootLogin(event)"
                    class="space-y-4 text-xs"
                >
                    <div>
                        <label
                            for="root-username"
                            class="block font-mono text-[11px] text-neutral-600 dark:text-neutral-400 mb-1.5"
                        >
                            "Username"
                        </label>
                        <input
                            id="root-username"
                            name="username"
                            type="text"
                            value="root"
                            autocomplete="username"
                            required=""
                            class={user_cls.as_str()}
                        />
                    </div>
                    <div>
                        <label
                            for="root-password"
                            class="block font-mono text-[11px] text-neutral-600 dark:text-neutral-400 mb-1.5"
                        >
                            "Root Password"
                        </label>
                        <input
                            id="root-password"
                            name="password"
                            type="password"
                            placeholder="Enter root password"
                            autocomplete="current-password"
                            required=""
                            class={pass_cls.as_str()}
                        />
                    </div>
                    <p
                        id="root-login-error"
                        class="text-[11px] font-mono text-red-600 dark:text-red-400 min-h-[16px]"
                        aria-live="polite"
                    ></p>
                    <button
                        type="submit"
                        class="w-full py-2.5 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-xs font-semibold hover:opacity-85 active:scale-95 transition-all cursor-pointer"
                    >
                        "Unlock Management →"
                    </button>
                </form>
                <div class="pt-4 border-t border-black/10 dark:border-white/10 flex items-center justify-between text-[11px] font-mono text-neutral-500">
                    <a
                        href="/"
                        class="hover:text-neutral-950 dark:hover:text-white transition-colors no-underline"
                    >
                        "← Portfolio"
                    </a>
                    <span>"ROOT_USERNAME=root"</span>
                </div>
            </div>
        </section>
    })
}

pub fn render_root_login_page() -> String {
    render_root_login_page_with_copy(&SiteCopy::default())
}

pub fn render_root_login_page_with_copy(copy: &SiteCopy) -> String {
    base_layout_with_copy("Root Login", &render_root_login_body(), copy)
}

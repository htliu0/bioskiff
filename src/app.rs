use yew::prelude::*;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::HtmlInputElement;

use crate::catalog::{Module, Route, Tool, MODULES};
use crate::i18n::tr;
use crate::modules::{
    data_analysis::DataAnalysisPage,
    data_preparation::DataPreparationPage,
    scientific_visualization::ScientificVisualizationPage,
    sequence_processing::SequenceProcessingPage,
};

fn current_route() -> Route {
    let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
    Route::parse(&hash)
}

#[function_component(App)]
pub fn app() -> Html {
    let route = use_state_eq(current_route);
    let english = use_state(|| false);
    let en = *english;
    let toggle = {
        let english = english.clone();
        Callback::from(move |_| english.set(!en))
    };
    {
        let route = route.clone();
        use_effect_with((), move |_| {
            let window = web_sys::window().expect("window");
            let handler = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
                route.set(current_route());
                if let Some(w) = web_sys::window() { w.scroll_to_with_x_and_y(0.0, 0.0); }
            });
            window.add_event_listener_with_callback("hashchange", handler.as_ref().unchecked_ref()).unwrap();
            move || {
                let _ = window.remove_event_listener_with_callback("hashchange", handler.as_ref().unchecked_ref());
            }
        });
    }
    let (active, title, body) = match *route {
        Route::Home => ("", "", html! { <Home english={en}/> }),
        Route::Gallery(m) => (m.id, m.title(en), gallery(m, en)),
        Route::Tool(m, t) => {
            let panel = match m.id {
                "sequence" => html! { <SequenceProcessingPage key={t.id} english={en} tool={t}/> },
                "preparation" => html! { <DataPreparationPage key={t.id} english={en} tool={t}/> },
                "analysis" => html! { <DataAnalysisPage key={t.id} english={en} tool={t}/> },
                _ => html! { <ScientificVisualizationPage key={t.id} english={en} tool={t}/> },
            };
            (m.id, t.title(en), html! {
                <div class={classes!("inner",m.id)}>
                    {crumbs(m, Some(t), en)}
                    <div class="intro"><h1>{t.title(en)}</h1><p>{t.summary(en)}</p></div>
                    {panel}
                </div>
            })
        }
    };
    use_effect_with((title,en), move |_| {
        if let Some(d) = web_sys::window().and_then(|w| w.document()) {
            d.set_title(&if title.is_empty() { "BioSkiff v0.62".to_string() } else { format!("{} · BioSkiff v0.62", title) });
            if let Some(root) = d.document_element() {
                let _ = root.set_attribute("lang", if en { "en" } else { "zh-CN" });
            }
        }
    });
    html! {
        <div class="shell">
            <header><div class="wrap bar">
                <a class="brand" href="#/" aria-label="BioSkiff v0.62">
                    <img src="assets/mark.svg" alt=""/><b>{"BioSkiff"}</b><span>{"v0.62"}</span>
                </a>
                <nav aria-label={tr(en,"主导航","Main navigation")}>
                    <a href="#/" class={if active.is_empty() {"active"} else {""}}>{tr(en,"首页","Home")}</a>
                    {for MODULES.iter().map(|m| html!{
                        <a href={m.link()} class={if active==m.id {"active"} else {""}}>{m.short(en)}</a>
                    })}
                </nav>
                <button class="lang" onclick={toggle} aria-label={tr(en,"切换到英文","Switch to Chinese")}>
                    <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></svg>
                    {tr(en,"EN","中文")}
                </button>
            </div></header>
            <main class="wrap">{body}</main>
            <footer><div class="wrap foot">
                <span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2 4 5v7c0 5 4 8 8 10 4-2 8-5 8-10V5Z M8 12l3 3 5-6"/></svg>
                {tr(en,"数据仅在当前浏览器中处理","Your data stays in this browser")}</span>
                <span>{"BioSkiff v0.62"}</span>
            </div></footer>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct HomeProps { english: bool }

#[function_component(Home)]
fn home(props: &HomeProps) -> Html {
    let en = props.english;
    let query = use_state(String::new);
    let q = query.trim();
    let oninput = {
        let query = query.clone();
        Callback::from(move |e: InputEvent| query.set(e.target_unchecked_into::<HtmlInputElement>().value()))
    };
    let results: Vec<_> = MODULES.iter().flat_map(|m| m.tools.iter().copied().map(move |t| (m,t)))
        .filter(|(m,t)| t.matches(q) || m.title(false).contains(q) || m.title(true).to_lowercase().contains(&q.to_lowercase())).collect();
    let first = results.first().map(|(m,t)| m.tool_link(*t));
    let onkeydown = {
        let query = query.clone();
        Callback::from(move |e: KeyboardEvent| {
            if e.is_composing() { return; }
            if e.key()=="Escape" { query.set(String::new()); }
            if e.key()=="Enter" && !query.trim().is_empty() {
                if let (Some(url),Some(w)) = (&first,web_sys::window()) { let _ = w.location().set_hash(url); }
            }
        })
    };
    let quick = ["fasta","transpose","welch","bar"];
    html! {
        <div class="hero">
            <div class="hero-copy">
                <div class="kicker"><i></i>{tr(en,"4 个模块 · 32 个工具","4 modules · 32 tools")}</div>
                <h1>{tr(en,"生物信息学","Bioinformatics ")}<em>{tr(en,"工具箱","toolkit")}</em></h1>
                <p>{tr(en,"点击图中的模块浏览工具，或直接搜索工具名称。","Select a module in the illustration or search for a tool.")}</p>
                <div class="search-wrap">
                    <label class="search">
                        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="10" cy="10" r="7"/><path d="m15.2 15.2 5 5"/></svg>
                        <input type="search" aria-label={tr(en,"搜索工具","Search tools")} value={(*query).clone()} {oninput} {onkeydown}
                         autocomplete="off" placeholder={tr(en,"搜索工具，如 FASTA、Z-score…","Search tools, e.g. FASTA, Z-score…")}/>
                    </label>
                    if !q.is_empty() {
                        <div class="results">
                            if results.is_empty() { <p>{tr(en,"未找到工具，请尝试其他关键词。","No tools found. Try another keyword.")}</p> }
                            {for results.iter().map(|(m,t)| html!{
                                <a href={m.tool_link(*t)}>{t.title(en)}<small>{m.short(en)}</small></a>
                            })}
                        </div>
                    }
                </div>
                <div class="quick">
                    <h2>{tr(en,"快捷入口","Quick access")}</h2>
                    <div>{for MODULES.iter().zip(quick).map(|(m,id)| {
                        let t = m.get(id).expect("quick link in catalog");
                        html!{ <a class={m.id} href={m.tool_link(t)}><img src={format!("assets/{}.svg",m.id)} alt=""/>{t.title(en)}</a> }
                    })}</div>
                </div>
            </div>
            <div class="overview">
                <img draggable="false" alt={tr(en,"BioSkiff 四个功能模块","BioSkiff modules")} src="assets/overview.svg" width="1448" height="1086"/>
                <svg class="map" viewBox="0 0 1448 1086" preserveAspectRatio="xMidYMid meet" aria-label={tr(en,"按模块浏览","Browse by module")}>
                    {for MODULES.iter().map(|m| html!{
                        <a class={m.id} href={m.link()} tabindex="0" aria-label={m.title(en)}>
                            <title>{m.title(en)}</title>
                            <path d={m.path}/>
                        </a>
                    })}
                </svg>
            </div>
            <div class="mobile-list">{for MODULES.iter().map(|m| html!{
                <a class={m.id} href={m.link()}><img src={format!("assets/{}.svg",m.id)} alt=""/>{m.short(en)}</a>
            })}</div>
        </div>
    }
}

fn crumbs(m: &'static Module, tool: Option<Tool>, en: bool) -> Html {
    html! { <div class="crumbs">
        <a href="#/">{tr(en,"首页","Home")}</a><i>{"/"}</i>
        if let Some(t) = tool {
            <a href={m.link()}>{m.title(en)}</a><i>{"/"}</i><span>{t.title(en)}</span>
        } else { <span>{m.title(en)}</span> }
    </div> }
}

fn gallery(m: &'static Module, en: bool) -> Html {
    html! {
        <div class={classes!("inner",m.id)}>
            {crumbs(m,None,en)}
            <div class="intro">
                <h1>{m.title(en)}<small>{format!("{} {}",m.tools.len(),tr(en,"个工具","tools"))}</small></h1>
                <p>{m.summary(en)}</p>
            </div>
            <div class={classes!("cards", if m.tools.len()==4 {"four"} else {"three"})}>
                {for m.tools.iter().map(|t| html!{
                    <a class="card" href={m.tool_link(*t)}>
                        <div class="art"><img alt="" src={format!("assets/previews/{}.svg",t.id)}/></div>
                        <div class="card-body"><h2>{t.title(en)}</h2><p>{t.summary(en)}</p></div>
                    </a>
                })}
            </div>
        </div>
    }
}

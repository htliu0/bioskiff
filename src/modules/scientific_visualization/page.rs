use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

use crate::catalog::Tool;
use crate::components::{chart::build_svg, download::download_text};
use crate::core::statistics::parse_numbers;
use crate::i18n::tr;

#[derive(Properties, PartialEq)]
pub struct Props { pub english: bool, pub tool: Tool }

fn render_plot(kind: &str, title: &str, labels: &str, raw: &str, en: bool) -> Result<String,String> {
    let values = parse_numbers(raw)?;
    if kind == "histogram" {
        return Ok(build_svg(&[], &values, kind, title));
    }
    let mut fields: Vec<String> = labels.split([',','，','\n','\t']).map(|s|s.trim().to_string()).collect();
    if labels.trim().is_empty() { fields = (1..=values.len()).map(|i|i.to_string()).collect(); }
    if fields.len()!=values.len() || fields.iter().any(String::is_empty) {
        return Err(tr(en,"标签或 X 坐标的数量须与数值一致。","Provide one label or X value per observation.").into());
    }
    Ok(build_svg(&fields,&values,kind,title))
}

#[function_component(ScientificVisualizationPage)]
pub fn page(props: &Props) -> Html {
    let en = props.english;
    let id = props.tool.id;
    let scatter = id=="scatter";
    let histogram = id=="histogram";
    let title = use_state(|| "Expression response".to_string());
    let x = use_state(|| if scatter { "0, 10, 30, 50, 90, 150".to_string() } else if histogram { String::new() } else { "Control, Salt 50 mM, Salt 150 mM, Recovery".to_string() });
    let y = use_state(|| if scatter { "4.8, 5.2, 5.1, 7.4, 6.6, 10.2".to_string() } else { "4.8, 7.4, 10.2, 6.1".to_string() });
    let edit = |state: UseStateHandle<String>| Callback::from(move |e: InputEvent| {
        state.set(e.target_unchecked_into::<HtmlTextAreaElement>().value());
    });
    let svg = render_plot(id,&title,&x,&y,en);
    let download = {
        let svg = svg.clone();
        Callback::from(move |_| {
            if let Ok(s) = &svg { download_text(&format!("bioskiff_{}.svg",id),s,"image/svg+xml;charset=utf-8"); }
        })
    };
    html! {
        <div class="panels plot">
            <section class="panel">
                <div class="panel-top"><h2>{tr(en,"图形设置","Plot settings")}</h2></div>
                <label>{tr(en,"图形标题","Title")}<textarea class="single" value={(*title).clone()} oninput={edit(title.clone())}/></label>
                <label>{if scatter {tr(en,"X 坐标或分类标签","X values or categories")} else {tr(en,"分类标签","Categories")}}
                    <textarea class="compact" value={(*x).clone()} oninput={edit(x.clone())}/></label>
                <label>{tr(en,"Y 轴数值","Y values")}<textarea class="compact" value={(*y).clone()} oninput={edit(y.clone())}/></label>
                <p class="caption">{tr(en,"用逗号分隔，标签与数值一一对应。","Use commas to separate labels and values.")}</p>
            </section>
            <section class="panel">
                <div class="panel-top">
                    <h2>{tr(en,"实时预览","Live preview")}</h2>
                    <button class="primary" disabled={svg.is_err()} onclick={download}>{tr(en,"导出 SVG","Export SVG")}</button>
                </div>
                {match svg {
                    Ok(markup) => html!{ <div class="chart">{Html::from_html_unchecked(AttrValue::from(markup))}</div> },
                    Err(error) => html!{ <div role="alert">{error}</div> },
                }}
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separate_plot_types_and_label_validation() {
        for (id,element) in [("bar","rx=\"2\""),("line","<polyline"),("scatter","<circle")] {
            let svg = render_plot(id, "Demo", "0,1,10", "3,5,9", true).unwrap();
            assert!(svg.contains(element));
        }
        assert!(render_plot("line","Demo","a,b","1",false).is_err());
        assert!(render_plot("histogram","Demo","","1,2,2,3,5",true).unwrap().contains("rect"));
    }
}

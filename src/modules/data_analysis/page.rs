use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

use crate::catalog::Tool;
use crate::components::download::download_text;
use crate::core::statistics::{descriptive, mean_confidence_interval, one_way_anova, parse_numbers, pearson_correlation, welch_t_test};
use crate::i18n::tr;

#[derive(Properties, PartialEq)]
pub struct Props { pub english: bool, pub tool: Tool }

fn probability(p: f64) -> String {
    if p > 0.0 && p < 0.001 { format!("{:.5e}",p) } else { format!("{:.6}",p) }
}

fn calculate(id: &str, first: &str, second: &str, en: bool) -> Result<String,String> {
    let p_label = tr(en,"双侧 p 值","Two-sided p");
    let interpretation = |p: f64| if p < 0.05 {
        tr(en,"在 α = 0.05 水平下差异显著。","Significant at α = 0.05.")
    } else {
        tr(en,"在 α = 0.05 水平下差异不显著。","Not significant at α = 0.05.")
    };
    match id {
        "descriptive" => {
            let s = descriptive(&parse_numbers(first)?)?;
            Ok(format!("n = {}\n{} = {:.5}\n{} = {:.5}\nSD = {:.5}\nSE = {:.5}\nMin = {:.5}\nMax = {:.5}",
                s.n,tr(en,"均值","Mean"),s.mean,tr(en,"中位数","Median"),s.median,s.sd,s.se,s.min,s.max))
        }
        "welch" => {
            let a = parse_numbers(first)?;
            let b = parse_numbers(second)?;
            let test = welch_t_test(&a,&b)?;
            let sa = descriptive(&a)?;
            let sb = descriptive(&b)?;
            let mean = tr(en,"均值","Mean");
            Ok(format!("A   n = {}   {} = {:.4}   SD = {:.4}\nB   n = {}   {} = {:.4}   SD = {:.4}\n\nt = {:.5}\ndf = {:.4}\n{} = {}\n\n{}",
                sa.n,mean,sa.mean,sa.sd,sb.n,mean,sb.mean,sb.sd,test.statistic,test.df,p_label,probability(test.p_value),interpretation(test.p_value)))
        }
        "pearson" => {
            let r = pearson_correlation(&parse_numbers(first)?, &parse_numbers(second)?)?;
            Ok(format!("n = {}\nr = {:.6}\n{} = {}", r.n, r.r, p_label, probability(r.p_value)))
        }
        "ci" => {
            let interval = mean_confidence_interval(&parse_numbers(first)?)?;
            Ok(format!("n = {}\n{} = {:.6}\n{} = [{:.6}, {:.6}]\n{}",
                parse_numbers(first)?.len(), tr(en,"均值","Mean"), interval.mean,
                tr(en,"95% 置信区间","95% confidence interval"), interval.lower, interval.upper,
                tr(en,"使用双侧 t 临界值。","Uses a two-sided t critical value.")))
        }
        "anova" => {
            let mut groups = Vec::new();
            let mut names = Vec::new();
            for line in first.lines().filter(|l| !l.trim().is_empty()) {
                let (name,values) = line.split_once(':').or_else(|| line.split_once('：'))
                    .ok_or(tr(en,"每行输入一组，格式为 组名: 数值","Use one group per line, e.g. A: 1, 2, 3"))?;
                names.push(name.trim());
                groups.push(parse_numbers(values)?);
            }
            let t = one_way_anova(&groups)?;
            let df2 = groups.iter().map(Vec::len).sum::<usize>() - groups.len();
            Ok(format!("{}\n\n{} = {:.0}\n{} = {}\nF = {:.6}\np = {}\n\n{}",
                names.join(", "),tr(en,"组间自由度","Between-group df"),t.df,tr(en,"组内自由度","Within-group df"),df2,
                t.statistic,probability(t.p_value),interpretation(t.p_value)))
        }
        _ => Err("Unknown statistical method".into())
    }
}

#[function_component(DataAnalysisPage)]
pub fn page(props: &Props) -> Html {
    let id = props.tool.id;
    let en = props.english;
    let (one,two,label1,label2) = match id {
        "anova" => ("Control: 4.8, 5.2, 4.5, 5.0, 4.9\nSalt_50: 7.1, 7.8, 7.4, 7.6, 7.2\nSalt_150: 10.2, 9.7, 10.8, 10.1, 10.5","",tr(en,"每行一组，格式为 组名: 数值","One group per line, e.g. A: 1, 2, 3"),""),
        "welch" => ("5.1, 5.4, 4.9, 5.2, 5.0","7.1, 7.4, 7.8, 7.2, 7.6",tr(en,"A 组","Group A"),tr(en,"B 组","Group B")),
        "pearson" => ("1, 2, 3, 4, 5, 6","2.1, 3.8, 5.9, 8.2, 9.7, 12.1","X","Y"),
        "ci" => ("4.8, 5.2, 4.5, 5.0, 4.9, 5.1","",tr(en,"数值列表","Numeric values"),""),
        _ => ("4.8, 5.2, 4.5, 5.0, 4.9, 5.1","",tr(en,"数值列表","Numeric values"),""),
    };
    let a = use_state(|| one.to_string());
    let b = use_state(|| two.to_string());
    let output = use_state(String::new);
    let error = use_state(String::new);
    let edit = |state: UseStateHandle<String>| {
        let output = output.clone();
        let error = error.clone();
        Callback::from(move |e: InputEvent| {
            state.set(e.target_unchecked_into::<HtmlTextAreaElement>().value());
            output.set(String::new());
            error.set(String::new());
        })
    };
    let set_fields = |blank: bool| {
        let a = a.clone();
        let b = b.clone();
        let output = output.clone();
        let error = error.clone();
        Callback::from(move |_| {
            a.set(if blank { String::new() } else { one.to_string() });
            b.set(if blank { String::new() } else { two.to_string() });
            output.set(String::new());
            error.set(String::new());
        })
    };
    let run = {
        let a = a.clone();
        let b = b.clone();
        let output = output.clone();
        let error = error.clone();
        Callback::from(move |_| match calculate(id,&a,&b,en) {
            Ok(text) => { output.set(text); error.set(String::new()); }
            Err(msg) => { output.set(String::new()); error.set(msg); }
        })
    };
    let download = {
        let output = output.clone();
        let title = props.tool.title(en);
        Callback::from(move |_| download_text(&format!("bioskiff_{}.txt",id),&format!("{}\n{}",title,*output),"text/plain;charset=utf-8"))
    };
    html! {
        <div class="panels">
            <section class="panel">
                <div class="panel-top"><h2>{tr(en,"输入数据","Input")}</h2></div>
                <label>{label1}<textarea class={if two.is_empty() {""} else {"compact"}} spellcheck="false" value={(*a).clone()} oninput={edit(a.clone())}/></label>
                if !two.is_empty() {
                    <label>{label2}<textarea class="compact" spellcheck="false" value={(*b).clone()} oninput={edit(b.clone())}/></label>
                }
                <p class="caption">{tr(en,"数值之间可用逗号、分号或空格分隔。","Separate numbers with commas, semicolons or spaces.")}</p>
                <div class="actions">
                    <button onclick={set_fields(false)}>{tr(en,"载入示例","Example")}</button>
                    <button onclick={set_fields(true)}>{tr(en,"清空","Clear")}</button>
                    <button class="primary" onclick={run}>{tr(en,"运行分析","Analyze")}</button>
                </div>
            </section>
            <section class="panel">
                <div class="panel-top">
                    <h2>{tr(en,"分析结果","Results")}</h2>
                    <button disabled={output.is_empty()} onclick={download}>{tr(en,"下载 TXT","Download TXT")}</button>
                </div>
                if !error.is_empty() { <div role="alert">{(*error).clone()}</div> }
                <textarea class="output" readonly=true aria-label={tr(en,"分析结果","Results")} value={(*output).clone()} placeholder={tr(en,"运行后在这里查看结果。","Run the tool to view results.")}/>
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statistical_cards_dispatch_correctly() {
        assert!(calculate("descriptive","1 2 3","",true).unwrap().contains("Mean = 2.00000"));
        assert!(calculate("welch","1 2 3","5 6 7",true).unwrap().contains("df = 4.0000"));
        assert!(calculate("pearson","1 2 3","2 4 6",true).unwrap().contains("r = 1.000000"));
        assert!(calculate("anova","A: 1 2 3\nB: 5 6 7","",true).unwrap().contains("F = 24.000000"));
        assert!(calculate("ci","1 2 3 4 5","",true).unwrap().contains("95% confidence interval"));
    }
}

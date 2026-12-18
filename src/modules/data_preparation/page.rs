use web_sys::{HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::catalog::Tool;
use crate::components::{download::download_text, file_upload::FileUpload};
use crate::core::table::{parse_auto, transform_column, Table, TransformKind};
use crate::i18n::tr;

#[derive(Properties, PartialEq)]
pub struct Props { pub english: bool, pub tool: Tool }

fn display_table(table: &Table, en: bool) -> Html {
    html! {
        <>
            <p class="caption">{format!("{} {} × {} {}",table.rows.len(),tr(en,"行","rows"),table.headers.len(),tr(en,"列","columns"))}
                if table.rows.len() > 8 { {tr(en," · 仅预览前 8 行"," · First 8 rows shown")} }
            </p>
            <div class="table-wrap"><table>
                <thead><tr>{for table.headers.iter().map(|h| html!{<th>{h}</th>})}</tr></thead>
                <tbody>{for table.rows.iter().take(8).map(|row| html!{
                    <tr>{for row.iter().map(|v| html!{<td>{v}</td>})}</tr>
                })}</tbody>
            </table></div>
        </>
    }
}

fn prepare(id: &str, raw: &str, col: usize) -> Result<Table, String> {
    let table = parse_auto(raw)?;
    match id {
        "drop_missing" => Ok(table.drop_missing_rows()),
        "deduplicate" => Ok(table.remove_duplicate_rows()),
        "transpose" => Ok(table.transpose()),
        "fill_missing" => table.fill_missing_numeric_mean(col),
        "preview" => Ok(table),
        _ => transform_column(&table,col,TransformKind::from_key(id).ok_or_else(|| "Unknown transformation".to_string())?),
    }
}

#[function_component(DataPreparationPage)]
pub fn page(props: &Props) -> Html {
    let en = props.english;
    let id = props.tool.id;
    let live = id=="preview";
    let transform = TransformKind::from_key(id).is_some() || id == "fill_missing";
    let sample = match id {
        "drop_missing"|"deduplicate" => include_str!("../../../examples/cleanup.csv"),
        "arcsine" => include_str!("../../../examples/proportions.csv"),
        _ => include_str!("../../../examples/expression.csv"),
    };
    let input = use_state(|| sample.to_owned());
    let column = use_state(|| 1usize);
    let result = use_state(|| None::<Result<Table,String>>);
    let change = {
        let input = input.clone();
        let result = result.clone();
        Callback::from(move |text: String| {
            input.set(text);
            result.set(None);
        })
    };
    let oninput = change.reform(|e: InputEvent| e.target_unchecked_into::<HtmlTextAreaElement>().value());
    let reset = change.reform(move |_: MouseEvent| sample.to_owned());
    let clear = change.reform(|_: MouseEvent| String::new());
    let parsed = use_memo(input.clone(), |raw| parse_auto(raw));
    let headers = parsed.as_ref().as_ref().map(|t| t.headers.as_slice()).unwrap_or_default();
    let selected = (*column).min(headers.len().saturating_sub(1));
    let onchange = {
        let column = column.clone();
        let result = result.clone();
        Callback::from(move |e: Event| {
            let v = e.target_unchecked_into::<HtmlSelectElement>().value();
            column.set(v.parse::<usize>().unwrap_or(0));
            result.set(None);
        })
    };
    let run = {
        let input = input.clone();
        let result = result.clone();
        Callback::from(move |_| result.set(Some(prepare(id, &input, selected))))
    };
    let ready = if live { Some(parsed.as_ref()) } else { (*result).as_ref() };
    let download = {
        let parsed = parsed.clone();
        let result = result.clone();
        Callback::from(move |_| {
            let ready = if live { Some(parsed.as_ref()) } else { (*result).as_ref() };
            if let Some(Ok(t)) = ready {
                download_text(&format!("bioskiff_{}.csv",id),&t.to_delimited(','),"text/csv;charset=utf-8");
            }
        })
    };
    html! {
        <div class="panels">
            <section class="panel">
                <div class="panel-top">
                    <h2>{tr(en,"输入表格","Input table")}</h2>
                    <FileUpload accept=".csv,.tsv,.txt" label={tr(en,"导入文件","Import file")} on_loaded={change}/>
                </div>
                <textarea spellcheck="false" aria-label={tr(en,"输入表格","Input table")} value={(*input).clone()} {oninput}/>
                if transform {
                    <label>{tr(en,"数值列","Numeric column")}
                        <select {onchange} value={selected.to_string()}>
                            {for headers.iter().enumerate().map(|(i,h)|html!{
                                <option value={i.to_string()} selected={i==selected}>{h}</option>
                            })}
                        </select>
                    </label>
                    <p class="caption">{if id == "fill_missing" {
                        tr(en,"空白数值将替换为所选列的观测均值。","Blank numeric cells are replaced with the observed column mean.")
                    } else {
                        tr(en,"转换结果将追加为新列。","Transformed values are appended as a new column.")
                    }}</p>
                }
                <div class="actions">
                    <button onclick={reset}>{tr(en,"载入示例","Example")}</button>
                    <button onclick={clear}>{tr(en,"清空","Clear")}</button>
                    if !live { <button class="primary" onclick={run}>{tr(en,"运行","Run")}</button> }
                </div>
            </section>
            <section class="panel">
                <div class="panel-top">
                    <h2>{if live { tr(en,"实时预览","Live preview") } else { tr(en,"处理结果","Output") }}</h2>
                    <button disabled={!matches!(ready,Some(Ok(_)))} onclick={download}>{tr(en,"下载 CSV","Download CSV")}</button>
                </div>
                {match ready {
                    Some(Ok(table)) => display_table(table,en),
                    Some(Err(msg)) => html!{<div role="alert">{msg}</div>},
                    None => html!{<p class="empty">{tr(en,"运行后在这里查看结果。","Run the tool to view results.")}</p>},
                }}
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_table_cards_have_a_working_example() {
        let source = "id,rate\na,0.25\na,0.25\nb,0.8\nc,\n";
        for tool in crate::catalog::MODULES[1].tools {
            let table = prepare(tool.id, source, 1).unwrap();
            match tool.id {
                "preview" => assert_eq!(table.rows.len(), 4),
                "transpose" => assert_eq!(table.headers.len(), 5),
                "deduplicate" | "drop_missing" => assert_eq!(table.rows.len(), 3),
                "fill_missing" => assert_eq!(table.rows[3][1], "0.43333333"),
                _ => assert_eq!(table.headers.len(), 3),
            }
        }
    }
}

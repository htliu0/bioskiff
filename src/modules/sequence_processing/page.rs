use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

use crate::catalog::Tool;
use crate::components::{download::download_text, file_upload::FileUpload};
use crate::core::sequence::{summarize_fasta, summarize_fastq, summarize_protein_fasta, transform_fasta};
use crate::i18n::tr;

#[derive(Properties, PartialEq)]
pub struct Props { pub english: bool, pub tool: Tool }

fn calculate(id: &str, raw: &str, en: bool) -> Result<String,String> {
    match id {
        "fasta" => {
            let s = summarize_fasta(raw)?;
            Ok(format!("{} = {}\n{} = {}\nN50 = {}\nGC = {:.2}%\n{} = {}\n{} = {}",
                tr(en,"序列数","Records"),s.count,tr(en,"总长度","Total bases"),s.total_bases,s.n50,s.gc_percent,
                tr(en,"最短序列","Min length"),s.min_length,tr(en,"最长序列","Max length"),s.max_length))
        }
        "fastq" => {
            let s = summarize_fastq(raw)?;
            Ok(format!("Reads = {}\n{} = {}\n{} = {:.2}\nQ20 = {:.2}%\nQ30 = {:.2}%",
                s.reads,tr(en,"总碱基数","Total bases"),s.total_bases,tr(en,"平均读长","Mean length"),s.mean_length,s.q20_percent,s.q30_percent))
        }
        "protein" => {
            let s = summarize_protein_fasta(raw)?;
            let mut txt = format!("{} = {}\n{} = {}\n{} = {:.2} aa\n\n",
                tr(en,"序列数","Records"),s.records,tr(en,"氨基酸总数","Total residues"),s.total_amino_acids,tr(en,"平均长度","Mean length"),s.mean_length);
            for (id,len,mass) in s.per_record { txt.push_str(&format!("{} | {} aa | ≈ {:.2} Da\n",id,len,mass)); }
            txt.push_str(tr(en,"\n氨基酸组成\n","\nResidue counts\n"));
            for (aa,n) in s.composition { txt.push_str(&format!("{}  {}\n",aa,n)); }
            Ok(txt)
        }
        _ => transform_fasta(raw,id),
    }
}

#[function_component(SequenceProcessingPage)]
pub fn page(props: &Props) -> Html {
    let id = props.tool.id;
    let en = props.english;
    let sample = match id {
        "fastq" => include_str!("../../../examples/fastq_example.fastq"),
        "protein" => include_str!("../../../examples/protein.faa"),
        "rna_to_dna" | "rna_complement" | "rna_reverse_complement" => include_str!("../../../examples/rna.fasta"),
        _ => include_str!("../../../examples/sequence.fasta"),
    };
    let input = use_state(|| sample.to_owned());
    let output = use_state(String::new);
    let error = use_state(String::new);
    let change = {
        let input = input.clone();
        let output = output.clone();
        let error = error.clone();
        Callback::from(move |text: String| {
            input.set(text);
            output.set(String::new());
            error.set(String::new());
        })
    };
    let oninput = change.reform(|e: InputEvent| e.target_unchecked_into::<HtmlTextAreaElement>().value());
    let reset = change.reform(move |_: MouseEvent| sample.to_owned());
    let clear = change.reform(|_: MouseEvent| String::new());
    let run = {
        let input = input.clone();
        let output = output.clone();
        let error = error.clone();
        Callback::from(move |_| match calculate(id, &input, en) {
            Ok(text) => { output.set(text); error.set(String::new()); }
            Err(msg) => { output.set(String::new()); error.set(msg); }
        })
    };
    let ext = if matches!(id, "fasta"|"protein"|"fastq") { "txt" } else { "fasta" };
    let download = {
        let output = output.clone();
        Callback::from(move |_| download_text(&format!("bioskiff_{}.{}",id,ext), &output, "text/plain;charset=utf-8"))
    };
    let accept = match id {
        "fastq" => ".fq,.fastq,.txt",
        "protein" => ".faa,.fa,.fasta,.pep,.txt",
        _ => ".fa,.fna,.fasta,.txt",
    };
    let label = if id=="fastq" { "FASTQ" } else { "FASTA" };
    html! {
        <div class="panels">
            <section class="panel">
                <div class="panel-top">
                    <h2>{format!("{} {}",label,tr(en,"输入","input"))}</h2>
                    <FileUpload accept={accept} label={tr(en,"导入文件","Import file")} on_loaded={change}/>
                </div>
                <textarea aria-label={label} spellcheck="false" value={(*input).clone()} {oninput}/>
                <div class="actions">
                    <button onclick={reset}>{tr(en,"载入示例","Example")}</button>
                    <button onclick={clear}>{tr(en,"清空","Clear")}</button>
                    <button class="primary" onclick={run}>{tr(en,"运行","Run")}</button>
                </div>
            </section>
            <section class="panel">
                <div class="panel-top"><h2>{tr(en,"处理结果","Output")}</h2>
                    <button onclick={download} disabled={output.is_empty()}>{format!("{} {}",tr(en,"下载","Download"),ext.to_uppercase())}</button>
                </div>
                if !error.is_empty() { <div role="alert">{(*error).clone()}</div> }
                <textarea class="output" readonly=true aria-label={tr(en,"处理结果","Output")} value={(*output).clone()} placeholder={tr(en,"运行后在这里查看结果。","Run the tool to view results.")}/>
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sequence_cards_return_output() {
        for t in crate::catalog::MODULES[0].tools {
            let data = match t.id {
                "fastq" => include_str!("../../../examples/fastq_example.fastq"),
                "protein" => include_str!("../../../examples/protein.faa"),
                "rna_complement" | "rna_reverse_complement" | "rna_to_dna" => include_str!("../../../examples/rna.fasta"),
                _ => include_str!("../../../examples/sequence.fasta"),
            };
            let result = calculate(t.id, data, true).unwrap();
            assert!(!result.is_empty());
            if t.id == "fastq" { assert!(result.contains("Q30 = 50.00%")); }
            if t.id == "fasta" { assert!(result.contains("N50 = 25")); }
            if t.id == "translate" { assert!(result.contains("M")); }
        }
    }
}

use crate::{atomic_write, make_metadata, now_rfc3339, parse_frontmatter, render_document, slugify};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, fs, path::{Component, Path, PathBuf}};
use uuid::Uuid;

const MAX_MD:u64=16*1024*1024;
const MAX_ATTACHMENT:u64=10*1024*1024;
const WARN_TOTAL:u64=100*1024*1024;

#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct ImportItem{pub source:String,pub destination:Option<String>,pub action:String,pub reason:Option<String>}
#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct ImportReport{pub source:String,pub destination_instance:String,pub dry_run:bool,pub imported:usize,pub converted:usize,pub excluded:usize,pub unresolved_links:usize,pub unknown_frontmatter:usize,pub attachment_bytes:u64,pub warnings:Vec<String>,pub items:Vec<ImportItem>}
#[derive(Clone)]
struct Entry{relative:PathBuf,bytes:Vec<u8>,markdown:bool}
#[derive(Clone)]
struct WritePlan{source:String,target:PathBuf,bytes:Vec<u8>,action:String}
#[derive(Serialize,Deserialize)]
struct Journal{version:u8,stage_dir:String,writes:Vec<JournalWrite>,installed:Vec<String>}
#[derive(Serialize,Deserialize)]
struct JournalWrite{destination:String,staged:String}

pub fn print_report(r:&ImportReport){
 println!("Import source: {}",r.source);println!("Destination: {}",r.destination_instance);
 println!("Mode: {}",if r.dry_run{"dry-run (no writes)"}else{"applied"});
 println!("Imported: {}  Converted: {}  Excluded: {}",r.imported,r.converted,r.excluded);
 println!("Unresolved links: {}  Unknown frontmatter: {}",r.unresolved_links,r.unknown_frontmatter);
 for w in &r.warnings{println!("warning: {w}")}
 for i in &r.items{if let Some(d)=&i.destination{println!("{}: {} -> {}",i.action,i.source,d)}else{println!("exclude: {} ({})",i.source,i.reason.as_deref().unwrap_or("unknown"))}}
}

pub fn import_path(source:&Path,instance:&Path,apply:bool)->Result<ImportReport,String>{
 let source=source.canonicalize().map_err(|e|format!("{}: {e}",source.display()))?;
 if !source.is_dir(){return Err("import source must be a directory".into())}
 let root=instance.canonicalize().map_err(|e|format!("{}: {e}",instance.display()))?;
 crate::load_marker(&root)?;
 let mut r=ImportReport{source:source.display().to_string(),destination_instance:root.display().to_string(),dry_run:!apply,imported:0,converted:0,excluded:0,unresolved_links:0,unknown_frontmatter:0,attachment_bytes:0,warnings:Vec::new(),items:Vec::new()};
 let mut entries=Vec::new();scan(&source,&source,&mut entries,&mut r)?;
 let mut targets=HashMap::new();let mut writes=Vec::new();let mut counts:HashMap<String,usize>=HashMap::new();
 for e in entries.iter().filter(|e|e.markdown){if let Ok(text)=String::from_utf8(e.bytes.clone()){if let Ok((meta,_,_))=split_doc(&text,&e.relative){let project=meta.get("project").and_then(Value::as_str).map(slugify).filter(|s|!s.is_empty()).or_else(||project_from_path(&e.relative));let kind=classify(&e.relative,&meta,project.is_some());if let Ok(target)=destination(&e.relative,&kind,project.as_deref()){targets.insert(e.relative.clone(),target);}}}}
 for e in entries.iter().filter(|e|e.markdown){
  let text=match String::from_utf8(e.bytes.clone()){Ok(s) if s.len() as u64<=MAX_MD=>s,_=>{exclude(&mut r,&e.relative,"invalid UTF-8 or Markdown exceeds 16 MiB");continue}};
  let (meta,body,raw)=match split_doc(&text,&e.relative){Ok(v)=>v,Err(err)=>{exclude(&mut r,&e.relative,&err);continue}};
  let unknown:Vec<String>=meta.as_object().map(|o|o.keys().filter(|k|!["schema_version","type","title","created_at","updated_at","id","project","tags","source","status","kind"].contains(&k.as_str())).cloned().collect()).unwrap_or_default();
  if !unknown.is_empty(){r.unknown_frontmatter+=1;r.warnings.push(format!("{}: preserved unknown frontmatter fields: {}",e.relative.display(),unknown.join(", ")))}
  let project=meta.get("project").and_then(Value::as_str).map(slugify).filter(|s|!s.is_empty()).or_else(||project_from_path(&e.relative));
  let kind=classify(&e.relative,&meta,project.is_some());
  let target=destination(&e.relative,&kind,project.as_deref())?;
  let (converted,unresolved)=wikilinks(&body,&e.relative,&entries,&targets);
  r.unresolved_links+=unresolved;
  if unresolved>0{r.warnings.push(format!("{}: {unresolved} unresolved/ambiguous wikilinks preserved",e.relative.display()))}
  let body=if unknown.is_empty(){converted.clone()}else{format!("{}\n\n> Original frontmatter preserved verbatim:\n>\n{}",converted,raw.lines().map(|l|format!("> {l}")).collect::<Vec<_>>().join("\n"))};
  let title=meta.get("title").and_then(Value::as_str).filter(|s|!s.trim().is_empty()).map(str::to_string).or_else(||body.lines().find(|l|l.starts_with("# ")).map(|l|l[2..].trim().into())).unwrap_or_else(||e.relative.file_stem().and_then(|s|s.to_str()).unwrap_or("Imported note").replace('-'," ").replace('_'," "));
  let now=now_rfc3339()?;
  let status=if kind=="decision"{Some(meta.get("status").and_then(Value::as_str).filter(|s|["proposed","accepted","superseded","rejected"].contains(s)).unwrap_or("proposed"))}else{meta.get("status").and_then(Value::as_str)};
  let mut normalized=make_metadata(&kind,&title,project.as_deref(),status,None,&now);
  if let Some(s)=meta.get("source").and_then(Value::as_str){normalized["source"]=json!(s)}
  if let Some(id)=meta.get("id").and_then(Value::as_str){if Uuid::parse_str(id).is_ok(){normalized["id"]=json!(id)}}
  if let Some(tags)=meta.get("tags").and_then(Value::as_array){let values:Vec<String>=tags.iter().filter_map(Value::as_str).map(slugify).filter(|s|!s.is_empty()).collect();if !values.is_empty(){normalized["tags"]=json!(values)}}
  let rendered=render_document(&normalized,&body)?;
  let parsed=parse_frontmatter(&rendered,&target)?;
  let errors=crate::validate_document(&parsed,&target);
  if !errors.is_empty(){exclude(&mut r,&e.relative,&format!("normalized frontmatter invalid: {}",errors.join("; ")));continue}
  targets.insert(e.relative.clone(),target.clone());
  *counts.entry(target.to_string_lossy().into_owned()).or_default()+=1;
  writes.push(WritePlan{source:e.relative.display().to_string(),target,bytes:rendered.into_bytes(),action:if converted!=body{"convert".into()}else{"import".into()}});
 }
 for e in entries.iter().filter(|e|!e.markdown){
  if e.bytes.len() as u64>MAX_ATTACHMENT{exclude(&mut r,&e.relative,"attachment exceeds 10 MiB");continue}
  if let Some((kind,ext))=sniff(&e.bytes){
   let old=e.relative.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase();
   if old!=ext{r.warnings.push(format!("{}: extension mismatch; detected {kind}, stored as .{ext}",e.relative.display()))}
   let target=PathBuf::from("attachments").join(safe_name(&e.relative,Some(ext))?);
   *counts.entry(target.to_string_lossy().into_owned()).or_default()+=1;
   r.attachment_bytes+=e.bytes.len() as u64;
   writes.push(WritePlan{source:e.relative.display().to_string(),target,bytes:e.bytes.clone(),action:"import-attachment".into()});
  }else{exclude(&mut r,&e.relative,"not an allowed JPEG, PNG, GIF, WebP, PDF or UTF-8 plain-text attachment")}
 }
 if r.attachment_bytes>WARN_TOTAL{r.warnings.push(format!("attachments total {} bytes exceeds 100 MiB; warning only",r.attachment_bytes))}
 let collisions:Vec<_>=counts.iter().filter(|(_,n)|**n>1).map(|(p,_)|p.clone()).collect();
 for p in &collisions{r.warnings.push(format!("destination collision: {p}"))}
 let existing:Vec<_>=writes.iter().filter(|w|root.join(&w.target).exists()||fs::symlink_metadata(root.join(&w.target)).is_ok()).map(|w|w.target.display().to_string()).collect();
 for p in &existing{r.warnings.push(format!("destination exists; never overwritten: {p}"))}
 if !collisions.is_empty()||!existing.is_empty(){for w in &writes{r.items.push(ImportItem{source:w.source.clone(),destination:Some(w.target.display().to_string()),action:"blocked".into(),reason:Some("resolve collision explicitly".into())})}r.excluded+=writes.len();return Ok(r)}
 for w in &writes{if w.action=="convert"{r.converted+=1}else{r.imported+=1}r.items.push(ImportItem{source:w.source.clone(),destination:Some(w.target.display().to_string()),action:w.action.clone(),reason:None})}
 if apply{apply_transaction(&root,&writes)?;r.warnings.push("transaction completed; source was not modified".into())}
 Ok(r)
}

fn scan(root:&Path,dir:&Path,out:&mut Vec<Entry>,r:&mut ImportReport)->Result<(),String>{
 let mut children=fs::read_dir(dir).map_err(|e|format!("{}: {e}",dir.display()))?.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;children.sort_by_key(|e|e.file_name());
 for child in children{let path=child.path();let rel=path.strip_prefix(root).map_err(|_|"source path escaped root")?.to_path_buf();let name=child.file_name();if name==".obsidian"||name==".git"{continue}
 let m=fs::symlink_metadata(&path).map_err(|e|e.to_string())?;if m.file_type().is_symlink(){exclude(r,&rel,"symbolic link not followed");continue}
 if m.is_dir(){scan(root,&path,out,r)?}else if m.is_file(){let md=path.extension().and_then(|s|s.to_str()).map(|s|s.eq_ignore_ascii_case("md")).unwrap_or(false);let max=if md{MAX_MD}else{MAX_ATTACHMENT+1};if m.len()>max{exclude(r,&rel,"file exceeds import read limit");continue}let b=fs::read(&path).map_err(|e|format!("{}: {e}",path.display()))?;if b.len() as u64>max{exclude(r,&rel,"file grew beyond import read limit");continue}out.push(Entry{relative:rel,bytes:b,markdown:md})}}
 Ok(())
}
fn exclude(r:&mut ImportReport,p:&Path,reason:&str){r.excluded+=1;r.items.push(ImportItem{source:p.display().to_string(),destination:None,action:"exclude".into(),reason:Some(reason.into())})}
fn split_doc(s:&str,p:&Path)->Result<(Value,String,String),String>{if !s.starts_with("---\n")&&!s.starts_with("---\r\n"){return Ok((json!({}),s.into(),String::new()))}let parsed=parse_frontmatter(s,p)?;let first=s.find('\n').ok_or("frontmatter missing")?;let end=s[first+1..].find("\n---").map(|i|first+1+i).ok_or("frontmatter closing delimiter missing")?;Ok((parsed.metadata,parsed.body,s[first+1..end].into()))}
fn project_from_path(p:&Path)->Option<String>{let v:Vec<_>=p.components().filter_map(|c|match c{Component::Normal(x)=>x.to_str(),_=>None}).collect();if v.first()==Some(&"projects")&&v.len()>1{let s=slugify(v[1]);if !s.is_empty(){return Some(s)}}None}
fn classify(p:&Path,m:&Value,project:bool)->String{let v:Vec<_>=p.components().filter_map(|c|match c{Component::Normal(x)=>x.to_str(),_=>None}).collect();let declared=m.get("type").or_else(||m.get("kind")).and_then(Value::as_str).unwrap_or("");let kind=if declared=="capture"||v.first()==Some(&"inbox"){"capture"}else if v.last()==Some(&"state.md")&&project{"project-state"}else if (declared=="decision"||v.iter().any(|x|*x=="decisions"))&&project{"decision"}else if project{"project-note"}else if ["map","runbook","postmortem","reference"].contains(&declared){declared}else{"reference"};kind.to_string()}
fn safe_name(p:&Path,ext:Option<&str>)->Result<PathBuf,String>{let v:Vec<_>=p.components().filter_map(|c|match c{Component::Normal(x)=>x.to_str(),_=>None}).collect();if v.is_empty(){return Err("empty source path".into())}let mut out=PathBuf::new();for(i,x)in v.iter().enumerate(){if i+1==v.len(){let stem=Path::new(x).file_stem().and_then(|s|s.to_str()).unwrap_or("imported");let slug=if slugify(stem).is_empty(){"imported".into()}else{slugify(stem)};let e=ext.or_else(||Path::new(x).extension().and_then(|s|s.to_str())).unwrap_or("dat").to_ascii_lowercase();out.push(format!("{slug}.{e}"))}else{let slug=slugify(x);if !slug.is_empty(){out.push(slug)}}}Ok(out)}
fn destination(p:&Path,k:&str,project:Option<&str>)->Result<PathBuf,String>{let name=safe_name(p,Some("md"))?;let file=name.file_name().ok_or("filename missing")?;Ok(match k{"capture"=>PathBuf::from("inbox").join(file),"project-state"=>PathBuf::from("projects").join(project.ok_or("state project missing")?).join("state.md"),"decision"=>PathBuf::from("projects").join(project.ok_or("decision project missing")?).join("decisions").join(file),"project-note"=>PathBuf::from("projects").join(project.ok_or("project missing")?).join("notes").join(name),_=>PathBuf::from("reference").join(name)})}
fn wikilinks(body:&str,current:&Path,entries:&[Entry],targets:&HashMap<PathBuf,PathBuf>)->(String,usize){let mut out=String::new();let mut at=0;let mut unresolved=0;while let Some(i)=body[at..].find("[["){let start=at+i;out.push_str(&body[at..start]);let Some(j)=body[start+2..].find("]]")else{out.push_str(&body[start..]);return(out,unresolved)};let end=start+2+j;let mut alias=body[start+2..end].splitn(2,'|');let raw=alias.next().unwrap_or("").trim();let label=alias.next().map(str::trim);let mut frag=raw.splitn(2,'#');let name=frag.next().unwrap_or("").trim();let heading=frag.next();let found=resolve(name,current,entries,targets);if let(Some(dest),Some(current_dest))=(found,targets.get(current)){let mut link=relative_link(current_dest,&dest);if let Some(h)=heading{link.push('#');link.push_str(&slugify(h))}out.push('[');out.push_str(label.unwrap_or_else(||dest.file_stem().and_then(|s|s.to_str()).unwrap_or("note")));out.push_str("](");out.push_str(&link);out.push(')')}else{unresolved+=1;out.push_str(&body[start..end+2])}at=end+2}out.push_str(&body[at..]);(out,unresolved)}
fn resolve(n:&str,current:&Path,entries:&[Entry],targets:&HashMap<PathBuf,PathBuf>)->Option<PathBuf>{let mut found=Vec::new();for e in entries.iter().filter(|e|e.markdown){let rel=e.relative.to_string_lossy().replace('\\',"/");let stem=e.relative.file_stem().and_then(|s|s.to_str()).unwrap_or("");if rel==n||rel==format!("{n}.md")||stem.eq_ignore_ascii_case(n){if let Some(t)=targets.get(&e.relative){found.push(t.clone())}}}if found.len()==1{found.pop()}else{let candidate=current.parent().unwrap_or(Path::new("")).join(format!("{n}.md"));let exact:Vec<_>=entries.iter().filter(|e|e.markdown&&e.relative==candidate).filter_map(|e|targets.get(&e.relative).cloned()).collect();if exact.len()==1{exact.into_iter().next()}else{None}}}
fn relative_link(from:&Path,to:&Path)->String{let a:Vec<_>=from.parent().unwrap_or(Path::new("")).components().filter_map(|c|match c{Component::Normal(v)=>v.to_str(),_=>None}).collect();let b:Vec<_>=to.components().filter_map(|c|match c{Component::Normal(v)=>v.to_str(),_=>None}).collect();let mut n=0;while n<a.len()&&n<b.len()&&a[n]==b[n]{n+=1}let mut p=vec!["..";a.len()-n];p.extend(b[n..].iter().copied());p.join("/")}
fn sniff(b:&[u8])->Option<(&'static str,&'static str)>{if b.starts_with(b"\xff\xd8\xff"){return Some(("JPEG","jpg"))}if b.starts_with(b"\x89PNG\r\n\x1a\n"){return Some(("PNG","png"))}if b.starts_with(b"GIF87a")||b.starts_with(b"GIF89a"){return Some(("GIF","gif"))}if b.len()>=12&&&b[..4]==b"RIFF"&&&b[8..12]==b"WEBP"{return Some(("WebP","webp"))}if b.starts_with(b"%PDF-"){return Some(("PDF","pdf"))}if b.starts_with(b"\x7fELF")||b.starts_with(b"MZ")||b.starts_with(b"#!")||b.starts_with(&[0xfe,0xed,0xfa,0xce])||b.starts_with(&[0xfe,0xed,0xfa,0xcf])||b.starts_with(&[0xce,0xfa,0xed,0xfe])||b.starts_with(&[0xcf,0xfa,0xed,0xfe]){return None}let s=std::str::from_utf8(b).ok()?;if s.as_bytes().contains(&0)||s.chars().any(|c|c.is_control()&&!matches!(c,'\n'|'\r'|'\t')){return None}Some(("plain text","txt"))}
fn apply_transaction(root:&Path,writes:&[WritePlan])->Result<(),String>{let tmp=root.join(".engcrate/tmp");fs::create_dir_all(&tmp).map_err(|e|e.to_string())?;let stage=tmp.join(format!("import-{}",Uuid::new_v4()));fs::create_dir(&stage).map_err(|e|e.to_string())?;let mut j=Journal{version:1,stage_dir:stage.strip_prefix(root).unwrap_or(&stage).to_string_lossy().into(),writes:Vec::new(),installed:Vec::new()};for(i,w)in writes.iter().enumerate(){let name=format!("payload-{i:06}");fs::write(stage.join(&name),&w.bytes).map_err(|e|e.to_string())?;j.writes.push(JournalWrite{destination:w.target.to_string_lossy().into(),staged:name})}let jp=stage.join("journal.json");save_journal(&jp,&j)?;for w in writes{check_path(root,&w.target)?;let target=root.join(&w.target);let parent=target.parent().ok_or("target parent missing")?;fs::create_dir_all(parent).map_err(|e|e.to_string())?;check_path(root,w.target.parent().unwrap_or(Path::new("")))?;if let Err(e)=atomic_write(&target,&w.bytes,false){let rb=rollback(root,&stage,&j);return Err(format!("import failed: {e}; rollback: {rb:?}"))}j.installed.push(w.target.to_string_lossy().into());if let Err(e)=save_journal(&jp,&j){let rb=rollback(root,&stage,&j);return Err(format!("journal update failed: {e}; rollback: {rb:?}"))}}fs::remove_dir_all(&stage).map_err(|e|format!("import applied but staging cleanup failed: {e}"))?;Ok(())}
fn save_journal(p:&Path,j:&Journal)->Result<(),String>{atomic_write(p,&serde_json::to_vec_pretty(j).map_err(|e|e.to_string())?,true)}
fn check_path(root:&Path,rel:&Path)->Result<(),String>{if rel.components().any(|c|!matches!(c,Component::Normal(_))){return Err("destination traversal rejected".into())}let mut p=root.to_path_buf();for c in rel.components(){p.push(c.as_os_str());if let Ok(m)=fs::symlink_metadata(&p){if m.file_type().is_symlink(){return Err(format!("{}: symlink in destination path",p.display()))}}}Ok(())}
fn rollback(root:&Path,stage:&Path,j:&Journal)->Result<(),String>{let mut errors=Vec::new();for rel in j.installed.iter().rev(){let target=root.join(rel);let staged=j.writes.iter().find(|w|w.destination==*rel).map(|w|stage.join(&w.staged));let expected=staged.and_then(|p|fs::read(p).ok());if let Some(b)=expected{match fs::read(&target){Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},Ok(actual) if actual==b=>{if let Err(e)=fs::remove_file(&target){errors.push(format!("{}: {e}",target.display()))}},_=>errors.push(format!("{} changed; left untouched",target.display()))}}else{errors.push(format!("{} staging payload unavailable; left untouched",target.display()))}}if errors.is_empty(){fs::remove_dir_all(stage).map_err(|e|e.to_string())}else{Err(errors.join("; "))}}
pub fn recover_import(root:&Path,journal:&Path)->Result<(),String>{let root=root.canonicalize().map_err(|e|e.to_string())?;crate::load_marker(&root)?;let p=if journal.is_absolute(){journal.to_path_buf()}else{root.join(journal)};let j:Journal=serde_json::from_slice(&fs::read(&p).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;if j.version!=1{return Err("unsupported journal version".into())}let stage=root.join(&j.stage_dir);if !stage.starts_with(root.join(".engcrate/tmp"))||j.stage_dir.split('/').any(|part|part==".."){return Err("journal staging path escapes .engcrate/tmp".into())}let mut recovery=j;recovery.installed=recovery.writes.iter().map(|w|w.destination.clone()).collect();rollback(&root,&stage,&recovery)}

#[cfg(test)]mod tests{use super::*;
#[test]fn attachment_content_allowlist(){assert_eq!(sniff(b"\xff\xd8\xffx").unwrap().1,"jpg");assert_eq!(sniff(b"\x89PNG\r\n\x1a\nx").unwrap().1,"png");assert_eq!(sniff(b"GIF89ax").unwrap().1,"gif");assert_eq!(sniff(b"RIFFxxxxWEBPx").unwrap().1,"webp");assert_eq!(sniff(b"%PDF-1.7").unwrap().1,"pdf");assert_eq!(sniff(b"text\n").unwrap().1,"txt");}
#[test]fn rejects_executables_svg_and_binary(){assert!(sniff(b"\x7fELF").is_none());assert!(sniff(b"MZ").is_none());assert!(sniff(b"#!/bin/sh").is_none());assert!(sniff(b"<svg/>").is_none());assert!(sniff(b"a\0b").is_none());}
#[test]fn generic_without_project_uses_reference_and_keeps_path(){assert_eq!(destination(Path::new("folder/sub/a-note.md"),"reference",None).unwrap(),PathBuf::from("reference/folder/sub/a-note.md"));}
#[test]fn capture_decision_and_state_use_approved_paths(){assert_eq!(destination(Path::new("inbox/a.md"),"capture",None).unwrap(),PathBuf::from("inbox/a.md"));assert_eq!(destination(Path::new("projects/p/decisions/d.md"),"decision",Some("p")).unwrap(),PathBuf::from("projects/p/decisions/d.md"));assert_eq!(destination(Path::new("projects/p/state.md"),"project-state",Some("p")).unwrap(),PathBuf::from("projects/p/state.md"));}
#[test]fn ambiguous_wikilink_is_not_guessed(){let e=vec![Entry{relative:"a/Guide.md".into(),bytes:vec![],markdown:true},Entry{relative:"b/Guide.md".into(),bytes:vec![],markdown:true}];let mut t=HashMap::new();t.insert(PathBuf::from("a/Guide.md"),PathBuf::from("reference/a/guide.md"));t.insert(PathBuf::from("b/Guide.md"),PathBuf::from("reference/b/guide.md"));let(o,n)=wikilinks("[[Guide]]",Path::new("c.md"),&e,&t);assert_eq!(n,1);assert_eq!(o,"[[Guide]]");}
#[test]fn wikilink_alias_and_heading_convert(){let e=vec![Entry{relative:"Guide.md".into(),bytes:vec![],markdown:true}];let mut t=HashMap::new();t.insert(PathBuf::from("Guide.md"),PathBuf::from("reference/guide.md"));let(o,n)=wikilinks("[[Guide#Decisions|design]]",Path::new("x.md"),&e,&t);assert_eq!(n,0);assert_eq!(o,"[design](guide.md#decisions)");}
#[test]fn rollback_does_not_delete_changed_file(){let t=tempfile::tempdir().unwrap();let root=t.path();let stage=root.join(".engcrate/tmp/import");fs::create_dir_all(&stage).unwrap();fs::write(stage.join("payload"),b"original").unwrap();fs::write(root.join("note"),b"user edit").unwrap();let j=Journal{version:1,stage_dir:".engcrate/tmp/import".into(),writes:vec![JournalWrite{destination:"note".into(),staged:"payload".into()}],installed:vec!["note".into()]};assert!(rollback(root,&stage,&j).is_err());assert_eq!(fs::read(root.join("note")).unwrap(),b"user edit");}
}

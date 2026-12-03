use std::{collections::{BTreeMap,HashMap},io::{self,Read}};
#[derive(Clone,Debug,PartialEq)]struct Event{task:String,attempt:u32,cost:i64,occurred:i64,received:i64}
#[derive(Default)]struct Task{status:String,direct:i64,retry:i64,overhead:i64,attempts:std::collections::BTreeSet<u32>}
fn token(s:&str)->bool{!s.is_empty()&&s.len()<=64&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'-'||c==b'_')}
fn number(s:&str)->Result<i64,String>{let v=s.parse::<i64>().map_err(|_|"Invalid integer")?;if !(0..=1_000_000_000_000).contains(&v){return Err("Integer out of range".into())}Ok(v)}
fn calculate(input:&str)->Result<String,String>{
 let mut tasks:BTreeMap<String,Task>=BTreeMap::new();let mut events:HashMap<String,Event>=HashMap::new();let mut overhead=None;let mut cutoff=None;let mut duplicates=0;let mut input_cost=0i64;
 for l in input.lines(){let p:Vec<_>=l.split('\t').collect();match p.as_slice(){
 ["O",v]=>{if overhead.is_some(){return Err("Repeated overhead".into())}overhead=Some(number(v)?);},
 ["A",v]=>{if cutoff.is_some(){return Err("Repeated cutoff".into())}cutoff=Some(number(v)?);},
 ["T",id,status]=>{if !token(id)||!["success","failed","pending"].contains(status)||tasks.contains_key(*id){return Err("Invalid or duplicate task".into())}tasks.insert(id.to_string(),Task{status:status.to_string(),..Default::default()});},
 ["E",id,task,attempt,cost,occurred,received]=>{if !token(id)||!token(task){return Err("Invalid ID".into())}let attempt=number(attempt)?;if !(1..=100000).contains(&attempt){return Err("Invalid attempt".into())}let e=Event{task:task.to_string(),attempt:attempt as u32,cost:number(cost)?,occurred:number(occurred)?,received:number(received)?};input_cost+=e.cost;if input_cost>9_000_000_000_000_000{return Err("Aggregate input exceeds exact display bound".into())}if e.received<e.occurred{return Err("Received before occurrence".into())}if let Some(old)=events.get(*id){if old!=&e{return Err("Conflicting duplicate event".into())}duplicates+=1;}else{events.insert(id.to_string(),e);}},
 _=>return Err("Invalid row".into())}}
 let overhead=overhead.ok_or("Missing overhead")?;let cutoff=cutoff.ok_or("Missing cutoff")?;if input_cost+overhead>9_000_000_000_000_000{return Err("Aggregate input exceeds exact display bound".into())}if tasks.is_empty()||tasks.len()>1000||events.len()>100000{return Err("Invalid record count".into())}
 let mut deferred=0;let mut deferred_cost=0i64;let mut recognized=0;let mut late=0;
 for e in events.values(){let t=tasks.get_mut(&e.task).ok_or("Unknown task")?;if e.occurred>cutoff||e.received>cutoff{deferred+=1;deferred_cost+=e.cost;continue}recognized+=1;if e.received-e.occurred>3600{late+=1}t.direct+=e.cost;if e.attempt>1{t.retry+=e.cost}t.attempts.insert(e.attempt);}
 let count=tasks.len() as i64;let q=overhead/count;let remainder=overhead%count;for(i,t)in tasks.values_mut().enumerate(){t.overhead=q+if(i as i64)<remainder{1}else{0};}
 let direct:i64=tasks.values().map(|t|t.direct).sum();let retry:i64=tasks.values().map(|t|t.retry).sum();let failed:i64=tasks.values().filter(|t|t.status=="failed").map(|t|t.direct+t.overhead).sum();let success=tasks.values().filter(|t|t.status=="success").count();let total=direct+overhead;
 if total>9_000_000_000_000_000||deferred_cost>9_000_000_000_000_000{return Err("Total exceeds exact display bound".into())}
 let rows=tasks.iter().map(|(id,t)|format!("{{\"id\":\"{}\",\"status\":\"{}\",\"directMicros\":{},\"overheadMicros\":{},\"totalMicros\":{},\"retryMicros\":{},\"attempts\":{}}}",id,t.status,t.direct,t.overhead,t.direct+t.overhead,t.retry,t.attempts.len())).collect::<Vec<_>>().join(",");
 Ok(format!("{{\"directMicros\":{direct},\"overheadMicros\":{overhead},\"totalMicros\":{total},\"retryMicros\":{retry},\"failedTaskMicros\":{failed},\"successfulTasks\":{success},\"costPerSuccessMicros\":{},\"recognizedEvents\":{recognized},\"deferredEvents\":{deferred},\"deferredMicros\":{deferred_cost},\"duplicateEvents\":{duplicates},\"lateEvents\":{late},\"tasks\":[{rows}]}}",if success==0{"null".into()}else{(total as f64/success as f64).to_string()}))
}
fn main(){let mut input=String::new();if let Err(e)=io::stdin().take(20_000_001).read_to_string(&mut input){eprintln!("{e}");std::process::exit(2)}if input.len()>20_000_000{eprintln!("Input too large");std::process::exit(2)}match calculate(&input){Ok(s)=>println!("{s}"),Err(e)=>{eprintln!("{e}");std::process::exit(2)}}}
#[cfg(test)]mod tests{use super::*;const BASE:&str="A\t10000\nO\t5\nT\ta\tsuccess\nT\tb\tfailed\nE\te1\ta\t1\t10\t100\t101\nE\te2\tb\t2\t20\t100\t101\n";
#[test]fn exact_remainder(){let s=calculate(BASE).unwrap();assert!(s.contains("\"totalMicros\":35"));assert!(s.contains("\"overheadMicros\":3,\"totalMicros\":13"));assert!(s.contains("\"retryMicros\":20"));}
#[test]fn duplicates_are_idempotent(){let s=calculate(&(BASE.to_owned()+"E\te1\ta\t1\t10\t100\t101\n")).unwrap();assert!(s.contains("\"duplicateEvents\":1"));assert!(s.contains("\"totalMicros\":35"));}
#[test]fn conflicting_duplicate_rejected(){assert!(calculate(&(BASE.to_owned()+"E\te1\ta\t1\t11\t100\t101\n")).is_err());}
#[test]fn late_arrivals_deferred_until_cutoff(){let s=calculate(&(BASE.to_owned()+"E\te3\ta\t1\t100\t500\t11000\n")).unwrap();assert!(s.contains("\"deferredMicros\":100"));assert!(s.contains("\"totalMicros\":35"));}
#[test]fn unknown_task_and_negative_rejected(){assert!(calculate(&(BASE.to_owned()+"E\te3\tz\t1\t1\t100\t101\n")).is_err());assert!(calculate(&BASE.replace("O\t5","O\t-5")).is_err());}
#[test]fn oversized_aggregate_rejected(){let mut s="A\t10000\nO\t0\nT\ta\tsuccess\n".to_owned();for i in 0..9001{s.push_str(&format!("E\te{i}\ta\t1\t1000000000000\t100\t101\n"));}assert!(calculate(&s).unwrap_err().contains("Aggregate"));}
#[test]fn no_success_is_null(){let s=calculate(&BASE.replace("success","pending")).unwrap();assert!(s.contains("\"costPerSuccessMicros\":null"));}}

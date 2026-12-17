const extra = {USA:"美国",Turkey:"土耳其","Bosnia-Herzegovina":"波斯尼亚和黑塞哥维那","Czech Republic":"捷克","Republic of Korea":"韩国","Democratic Republic of the Congo":"刚果民主共和国",Curacao:"库拉索","Federated States of Micronesia":"密克罗尼西亚联邦",Abkhazia:"阿布哈兹"};
const en = new Intl.DisplayNames(["en"], { type: "region" });
const tr = new Intl.DisplayNames(["zh-CN"], { type: "region" });
const out = new Map(); const A="ABCDEFGHIJKLMNOPQRSTUVWXYZ";
for (const a of A) for (const b of A) { const c=a+b; let e,t; try{e=en.of(c);t=tr.of(c);}catch{continue;} if(e&&t&&e!==c&&t!==c) out.set(e,t); }
for (const [e,t] of Object.entries(extra)) out.set(e,t);
console.log("# Countries: English name, Chinese (CLDR data of Node and the forms of the AADR).");
for (const [e,t] of [...out].sort((x,y)=>x[0].localeCompare(y[0]))) console.log(`${e}\t${t}`);

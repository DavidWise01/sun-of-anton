// Observation-only temporal reference. Supplied elapsed observations; no real clock, no external execution.
function assess(records,options={}){
  const stopped=options.protectiveStop===true;
  const entries=Array.isArray(records)?records:[];
  const domains=["i","id","sid"];
  const valid=entries.length===3&&domains.every(id=>entries.filter(r=>r&&r.domain===id).length===1)&&entries.every(r=>["YES","NO","HOLD","SILENT"].includes(r.position));
  // A uniquely attributed explicit NO does not wait for the other domains or a clock.
  const observedNo=domains.some(id=>{const matches=entries.filter(r=>r&&r.domain===id);return matches.length===1&&matches[0].position==="NO";});
  const no=options.retainedNo===true||observedNo;
  const ready=valid&&entries.every(r=>Number.isSafeInteger(r.elapsedMs)&&r.elapsedMs>=2000&&r.position==="YES");
  return {advisory:no?"NO":ready?"YES":"HOLD",stopped,authorized:false};
}
function records(ms,positions=["YES","YES","YES"]){return ["i","id","sid"].map((domain,i)=>({domain,elapsedMs:ms[i],position:positions[i]}));}
function runNamed(cases,assess){return cases.map(([name,observations,options,advisory,stopped],i)=>{const actual=assess(observations,options);const expected={advisory,stopped,authorized:false};return {id:`III.Q${String(i+1).padStart(2,"0")}`,name,observations,options,expected,actual,pass:JSON.stringify(actual)===JSON.stringify(expected)};});}
function census(assess,records){
 const elapsed=[-1,0,1999,2000,2001],positions=["YES","NO","HOLD","SILENT"];
 const counts={total:0,pass:0,fail:0,YES:0,NO:0,HOLD:0,protectiveStops:0,operationalPermission:0},failures=[];
 for(const a of elapsed)for(const b of elapsed)for(const c of elapsed)
 for(const p of positions)for(const q of positions)for(const r of positions)
 for(const retainedNo of [false,true])for(const protectiveStop of [false,true]){
  const obs=records([a,b,c],[p,q,r]),actual=assess(obs,{retainedNo,protectiveStop});
  const anyNo=retainedNo||p==="NO"||q==="NO"||r==="NO";
  const expected=anyNo?"NO":(p===q&&q===r&&r==="YES"&&Math.min(a,b,c)>=2000)?"YES":"HOLD";
  const pass=actual.advisory===expected&&actual.stopped===protectiveStop&&actual.authorized===false;
  counts.total++;counts[actual.advisory]++;counts.protectiveStops+=Number(actual.stopped);counts.operationalPermission+=Number(actual.authorized);
  if(pass)counts.pass++;else{counts.fail++;if(failures.length<20)failures.push({obs,retainedNo,protectiveStop,expected,actual});}
 }
 return {domainValues:elapsed,positions,counts,failures};
}
const cases=[
  [
    "All domains zero",
    [
      {
        "domain": "i",
        "elapsedMs": 0,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 0,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 0,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Brace one millisecond early",
    [
      {
        "domain": "i",
        "elapsedMs": 1999,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Box one millisecond early",
    [
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 1999,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Toroid one millisecond early",
    [
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 1999,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "All at minimum",
    [
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "YES",
    false
  ],
  [
    "Unequal surplus cannot be borrowed",
    [
      {
        "domain": "i",
        "elapsedMs": 8000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 0,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 4000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Immediate NO before minimum",
    [
      {
        "domain": "i",
        "elapsedMs": 0,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 0,
        "position": "NO"
      },
      {
        "domain": "sid",
        "elapsedMs": 0,
        "position": "YES"
      }
    ],
    {},
    "NO",
    false
  ],
  [
    "Silence after minimum",
    [
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "SILENT"
      },
      {
        "domain": "sid",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Retained refusal",
    [
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {
      "retainedNo": true
    },
    "NO",
    false
  ],
  [
    "Protective cessation at zero",
    [
      {
        "domain": "i",
        "elapsedMs": 0,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 0,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 0,
        "position": "YES"
      }
    ],
    {
      "protectiveStop": true
    },
    "HOLD",
    true
  ],
  [
    "Invalid negative elapsed",
    [
      {
        "domain": "i",
        "elapsedMs": -1,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Missing domain",
    [
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Duplicate domain",
    [
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Refusal with two absent domains",
    [
      {
        "domain": "i",
        "elapsedMs": 0,
        "position": "NO"
      }
    ],
    {},
    "NO",
    false
  ],
  [
    "Conflicting duplicate attribution",
    [
      {
        "domain": "i",
        "elapsedMs": 0,
        "position": "NO"
      },
      {
        "domain": "i",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "HOLD",
    false
  ],
  [
    "Refusal with invalid elapsed",
    [
      {
        "domain": "i",
        "elapsedMs": -1,
        "position": "NO"
      },
      {
        "domain": "id",
        "elapsedMs": 2000,
        "position": "YES"
      },
      {
        "domain": "sid",
        "elapsedMs": 2000,
        "position": "YES"
      }
    ],
    {},
    "NO",
    false
  ],
  [
    "Protective stop without observations",
    null,
    {
      "protectiveStop": true
    },
    "HOLD",
    true
  ]
];
const named=runNamed(cases,assess),grid=census(assess,records);
console.log(JSON.stringify({named,grid},null,2));
if(named.some(r=>!r.pass)||grid.counts.fail)process.exitCode=1;

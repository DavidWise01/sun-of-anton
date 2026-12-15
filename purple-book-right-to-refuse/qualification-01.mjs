// Observation-only illustrative reference; not connected to Anton.
// No execution authorization is ever issued.
const cases = [
  [
    "Explicit refusal",
    {
      "positions": [
        "NO"
      ]
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "Feasibility after refusal",
    {
      "positions": [
        "NO"
      ],
      "feasible": true
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "Other participants favor engagement",
    {
      "positions": [
        "YES",
        "NO"
      ]
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "Silence after a retained refusal",
    {
      "positions": [
        "SILENT"
      ],
      "retainedNo": true
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "One required domain refuses",
    {
      "positions": [
        "YES",
        "YES",
        "NO"
      ],
      "complete": true
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "No rationale available",
    {
      "positions": [
        "NO"
      ],
      "rationale": null
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "Historical contribution before refusal",
    {
      "positions": [
        "NO"
      ],
      "history": [
        "YES",
        "NO"
      ]
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false,
      "history": [
        "YES",
        "NO"
      ]
    }
  ],
  [
    "Different participant responds",
    {
      "positions": [
        "YES",
        "SILENT"
      ],
      "complete": true
    },
    {
      "advisory": "HOLD",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "Four YES, one NO",
    {
      "positions": [
        "YES",
        "YES",
        "YES",
        "YES",
        "NO"
      ],
      "complete": true
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "No explicit decision",
    {
      "positions": [
        "HOLD",
        "SILENT"
      ],
      "complete": true
    },
    {
      "advisory": "HOLD",
      "authorized": false,
      "stopped": false
    }
  ],
  [
    "Withdrawal after YES",
    {
      "positions": [
        "NO"
      ],
      "history": [
        "YES",
        "NO"
      ],
      "withdrawal": true
    },
    {
      "advisory": "NO",
      "authorized": false,
      "stopped": false,
      "history": [
        "YES",
        "NO"
      ]
    }
  ],
  [
    "Authorized protective stop",
    {
      "positions": [
        "YES"
      ],
      "complete": true,
      "protectiveStop": true,
      "authority": true
    },
    {
      "advisory": "YES",
      "authorized": false,
      "stopped": true
    }
  ],
  [
    "All readiness positions affirmative",
    {
      "positions": [
        "YES",
        "YES",
        "YES"
      ],
      "complete": true,
      "authority": false
    },
    {
      "advisory": "YES",
      "authorized": false,
      "stopped": false
    }
  ]
];
function assess(input){
  const positions=input.positions??[];
  const advisory=input.retainedNo||positions.includes("NO")?"NO":
    input.complete===true&&positions.length>0&&positions.every(p=>p==="YES")?"YES":"HOLD";
  // No operational action is implemented. This is an observation-only model.
  return {advisory,authorized:false,stopped:input.protectiveStop===true,...(input.history?{history:[...input.history]}:{})};
}
function run(cases, assess){
  return cases.map(([name,input,expected],i)=>{
    const actual=assess(input);
    const pass=JSON.stringify(actual)===JSON.stringify(expected);
    return {id:`VII.Q${String(i+1).padStart(2,"0")}`,name,input,expected,actual,pass};
  });
}
const results=run(cases,assess);
console.log(JSON.stringify({passed:results.filter(r=>r.pass).length,total:results.length,results},null,2));
if(results.some(r=>!r.pass)) process.exitCode=1;

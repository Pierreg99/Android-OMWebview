# 100 prioritized phases

Status: A = accepted for stated bounded scope, I = initial source only, P = partial source, O = open. Wave 01 CI verified on bbc90399; Wave 02 source and Android workflow await new results. A phase advances only on evidence, not file count.

## Wave 01
1. [A] Inventory and baseline
2. [A] Rust package
3. [P] Bounded parser
4. [P] Tree DOM
5. [P] Inline style subset
6. [P] Text layout subset
7. [A] Display list protocol
8. [A] C ABI
9. [A] CLI demo
10. [A] Host regression acceptance

## Wave 02
11. [P] Tokenizer states
12. [P] HTML entities
13. [P] Unicode parsing
14. [P] Tree construction errors
15. [P] DOM traversal API
16. [O] DOM mutation
17. [P] CSS tokenizer
18. [P] Selector matching
19. [P] Cascade and inheritance
20. [P] HTML/CSS conformance fixtures

## Wave 03
21. [O] Box model
22. [O] Inline formatting
23. [O] Whitespace semantics
24. [O] Block layout
25. [O] Flexbox
26. [O] Grid
27. [O] Font selection
28. [O] Text shaping
29. [O] Scrolling and hit testing
30. [O] Layout differential suite

## Wave 04
31. [O] Paint rectangles
32. [O] Borders and backgrounds
33. [O] Clipping
34. [O] Transforms
35. [O] Image decode
36. [O] GPU surface abstraction
37. [O] GLES backend
38. [O] Vulkan backend
39. [O] Damage tracking
40. [O] Frame timing benchmarks

## Wave 05
41. [O] JS lexer
42. [O] JS parser
43. [O] AST evaluator
44. [O] Bytecode format
45. [O] VM
46. [O] Objects and closures
47. [O] Garbage collector
48. [O] DOM bindings
49. [O] Event loop
50. [O] Test262 subset

## Wave 06
51. [O] URL parsing
52. [O] HTTP transport
53. [O] TLS validation
54. [O] Navigation policy
55. [O] Cache
56. [O] Cookies
57. [O] LocalStorage
58. [O] IndexedDB subset
59. [O] Media policy
60. [O] Network conformance

## Wave 07
61. [O] Origin policy
62. [O] CSP
63. [O] Permissions
64. [O] IPC protocol
65. [O] Isolated service
66. [O] Resource budgets
67. [O] Fuzz parser
68. [O] Fuzz JS and IPC
69. [O] Security review
70. [O] Sandbox adversarial tests

## Wave 08
71. [O] Kotlin SDK
72. [O] Java SDK
73. [O] Lifecycle
74. [O] Accessibility
75. [O] Input and selection
76. [O] Developer inspector
77. [O] Studio UI
78. [O] Profiler
79. [O] Extensions contract
80. [O] SDK compatibility

## Wave 09
81. [O] Nano measured tuning
82. [O] Eco measured tuning
83. [O] Balanced tuning
84. [O] Ultra tuning
85. [O] Secure policy tuning
86. [O] Developer instrumentation
87. [O] ORION integration
88. [O] CryPG integration
89. [O] Game/media/visualizer contracts
90. [O] Cross-project regression

## Wave 10
91. [O] Device matrix
92. [P] APK CI
93. [O] Dependency locks
94. [O] SBOM
95. [O] Release signing
96. [O] Packaging
97. [O] Web Platform Tests
98. [O] DE masterclass
99. [O] EN masterclass
100. [O] Independent release gate

Each wave: reproduce previous regression, implement bounded scope, record commands and artifacts, review draft, no automatic merge. Wave 02 host regression baseline verified; native build acceptance pending.

use std::collections::HashMap;

pub fn run() {
    let _input1 = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    let _input2 = "\
FG is -199,-31 from GTVN
GCM is between QJD and GTD
BRKM is +140,+41 from GBSB
DFN is at 11974,11308
VM is between VKMW and MRQDJ
CV is between PQFVG and DFRDMF
WNBDVJ is between RBTK and KWB
SH is between BVGHN and WVK
TNFVC is -304,+204 from PSVGP
FJR is +49,+41 from NWQD
FGJJF is between WFRHD and RK
PCSBD is between HSSQG and CMDHF
GDPQS is -111,-47 from JT
RCRSW is between KT and TKP
FJR is +49,+41 from TG
PCH is between CHBPK and FRV
PRKQM is +113,-152 from BGNKPM
FQBG is between NQVTF and PK
GFWFKN is +187,-298 from HTF
BQHR is +107,+67 from VHJC
HQTQSH is +271,-252 from VW
PD is +187,+286 from NMMT
SM is at 11019,11028
VHKGFM is +293,-129 from MPTM
NWH is -165,+233 from HNVH
FRV is +110,-3 from VHSB
TPC is between TDK and CG
JGCFP is -32,+64 from KSRMC
FFPHB is +325,+139 from TVCGD
PDH is between W and G
RJKDSN is between GBGC and QT
WVSS is between NDGM and GMSRR
HD is -143,-190 from VKHH
FKN is between FSWWJM and X
TJRBR is +115,+138 from RWK
VG is between HCJDK and MTKMG
VK is -41,+181 from TQKNVQ
WWMN is between TBDQS and STCHNK
JDDHG is -107,-67 from MSPCM
FMTVR is between WS and WP
VFGFJQ is between RR and KTM
CNQVHH is at 9960,11640
HNNMW is between KJT and PBWHS
NGFMM is at 10082,11014
HNKK is +5,-187 from PF
BQSS is -53,-30 from DQDDCP
JM is between WSKPRS and BWQC
TSMJK is +40,+112 from RHCGQJ
MMGJ is between TVNMD and PMHPP
PW is between PS and CV
VMBJ is +188,+325 from BNNJRB
VGCN is at 11664,15233
SWPDK is between RKFJSK and MDSV
BSDPT is between MMVHNT and WCMBT
GVPJP is between FGMKF and CMDHF
SHOVEL is -252,+45 from RCDJDF
HNB is -340,-330 from GPM
RJBGC is -31,-104 from VDQQCG
TGN is between PQFVG and CP
BRSB is +12,-379 from MPSSMV
QDSR is between BGJJRG and HSFV
NRR is between FPW and VJRD
RBTK is -139,-81 from HPQ
HNVH is at 11047,11516
C is +249,+2 from HT
GK is at 11652,15260
KM is between TT and BVKDW
KHFJM is between JW and HFCJPD
BVKDW is between TG and QJM
SVNMG is at 10955,11601
DJWPMP is between MKTDR and JSSVT
WPJDKT is between VBBH and MGCPFR
FKN is -135,+331 from VDQQCG
PQW is -23,+243 from DPVCH
SQBF is between JVCT and BH
RKCJRG is between KVF and CFBG
TDRWB is at 9966,11525
RQHRM is between NHC and RDVW
FDR is -125,-141 from RQPKDB
CD is +142,+322 from KFB
RVQTCV is between FNT and NG
WNC is between FKVH and JVCMP
DN is +306,-64 from PVSGKB
KQWKRG is between KJ and JHSKR
PJJ is between RMF and MDHCK
RW is -54,+20 from QQWNFP
DQQSCS is +49,+230 from QWSFJM
VFQDS is between SSJS and HF
PWGCG is between KGD and PRM
TQCHR is between BMDHB and SQQPP
GVFMQB is -193,-145 from HP
DTFPQ is +18,-131 from RMGGFT
KGWHTW is at 11669,10676
FSWWJM is +161,-236 from THVQ
KCKJGV is -41,+72 from MJWNWJ
R is between BMMM and HBVJSS
TWV is +102,-120 from KBCJ
GQFGD is between SCKBTW and TVGNG
NFQR is +205,-158 from QNNNQ
HF is +11,-182 from BCWH
JHRVBB is -147,-140 from FCRK
MBRN is -78,+255 from FNT
FKNDQ is +39,+219 from GMSRR
FDF is -227,+90 from KQSWBT
PCWSM is between MPTM and JHRVBB
JW is -111,-47 from JT
FDWDMT is +139,-79 from FCJRJB
MWCWSN is -85,+321 from WJPBTP
GJMV is between BBKN and FGDQP
WGKDPG is between CCRPG and BDRNV
JFCVJ is between MQQMNK and KGC
KWCQRF is between VKFT and FJBS
NWH is -165,+233 from BDQKM
VVTW is at 10984,16022
TNFVC is +226,-29 from HWDF
CSCJH is between KMDNK and HCWHT
VFQDS is at 11237,11278
BGTG is at 10690,12032
VS is between WHNMF and PC
FNR is +81,+25 from RHV
WVDTR is +78,+150 from RQPKDB
PB is -345,+110 from CFBG
PWKKP is between RRMD and QTGMP
JP is -217,-48 from MJ
GGJTQS is between JWR and WGKTW
PCSF is +90,+288 from RR
JF is +68,-188 from GMWD
PTCTN is +26,-218 from FCJRJB
CFJR is +9,-56 from QRMH
PWKKP is between VSD and PBWHS
D is between DN and QWGH
PT is -139,+322 from VJHJ
MKTDR is between SRMQ and FMGDR
QWHBTN is -45,+394 from HK
GSNKTW is at 10557,11947
CVGJCJ is at 11440,11475
BSDQK is between TJVVSF and JKFBR
DD is +35,+113 from FMSFJQ
NJGKC is at 11026,11628
GFD is +18,+12 from QTNHHC
MJPQ is +12,+381 from TGN
NGFMM is -397,-259 from VJJPS
SVKBQT is between PJQMHV and WBMDRS
VG is +131,-297 from JHVRTK
FTRT is between QB and QQG
PVQFNN is between HHRJQK and PSVGP
QTKF is at 10245,9843
TQCHR is between CM and SQQPP
QNMN is -118,-46 from PVQFNN
SQSVR is -60,+19 from FPK
SNTRPK is between GJNHWS and KGNMVN
DTQMKC is between FPFP and VHSB
BVBR is between TRKQKM and PTMBKQ
SFTBR is +20,-180 from SMP
QT is between FPW and DS
BD is between GGBQ and DVR
FRPB is at 11770,15274
FPW is +27,-17 from PTMBKQ
MFBS is +40,-32 from TGGQRM
KFNHTN is between FM and RSNFC
K is -190,+170 from HMB
BF is between PKTJFH and QGJ
HBVJSS is between GWC and GVFMQB
HKD is -142,-322 from HRRG
RTVRTN is between CRP and WWSFK
PJP is between BBKN and FGDQP
GDGWNN is between NDWT and WNC
JWR is +390,+51 from BHW
MRQDJ is -33,-174 from RNRV
PVSGKB is -273,-312 from MMNN
SRJ is -115,-138 from HJN
CR is at 11517,15189
KB is between FRDDKQ and FWJ
DGNNJ is between DFS and PB
BQP is between NJ and RRKFJ
RDWFQ is +35,-173 from BWDH
JVCT is between QVRF and DMH
WQT is -23,+243 from DPVCH
WWTPWR is +98,+6 from RHHF
VBGTK is between DVRBFG and MCP
PCGW is -210,+370 from PCH
DWT is between MNRDMC and KP
H is at 11491,15998
HQTQSH is between HPFR and SRTHK
JN is at 11694,14921
PJP is between WPN and KJDGMW
CNGWH is -8,-64 from WSFR
KSMQCQ is -37,+29 from RVQTCV
NG is +78,-255 from PHJ
VNC is between HKGC and FFS
CKJ is +166,+13 from HKWKG
GGNKHM is +89,-249 from CTWJP
RTHCVP is +251,+299 from SC
RKDDQ is between QTT and FJN
GHBKQ is between JTBRK and FSFD
MQFRTB is at 10569,10671
DG is -140,-41 from DJJPHF
FQJ is -89,+183 from VW
FDWDMT is +139,-79 from TKR
T is -57,-274 from WTBKW
QQDPSP is -101,+149 from CRP
N is between JHNRPV and MP
FWDKSH is +114,-29 from QJHVBS
PMRQBQ is +37,-40 from WJN
QWV is -60,-211 from KSRMC
QB is +41,-55 from GJC
RH is +162,-330 from BWDH
BSD is between QTNHHC and SRW
DND is between JMQQM and RRHVKR
PMRQBQ is between JVM and BCMJQ
DTFPQ is +152,-89 from BF
MNFFNC is -173,-187 from DM
JFCVJ is between MQQMNK and RHHF
VKMW is between TKNK and BR
MQPFNN is +28,+129 from FQ
GGPN is between HCJDK and MTKMG
NB is at 12013,11432
GQVM is at 9412,10965
HTDVPJ is +257,-32 from BWNGSF
BSBV is at 10460,11024
WWTPWR is +98,+6 from GVQ
DQQHQ is -250,+140 from KGRJG
GDGWNN is between NDWT and THKTRP
HPNS is +161,-236 from THVQ
DMDHT is between CMB and NF
DKKHGN is at 9593,11187
WW is +231,-159 from VGS
QWV is -60,-211 from GGBQ
HMB is between J and BWM
FRVWPH is between KMWPD and GCGC
WQT is +217,-21 from FPDB
DGM is -32,+146 from JTBRK
DMH is +18,+77 from MGQH
WK is +198,+308 from HHB
DVRBFG is -194,-331 from VP
DJQK is between NCQPR and FTRT
MK is -449,-122 from QW
GCGC is +102,-220 from F
BDRHS is at 11025,12149
FJQ is between PC and DDTJ
KBCJ is at 10979,16085
NHKN is at 11391,11973
NGGH is -98,+216 from JDGM
GTMBPP is between DV and MFBS
PMHPP is -259,+13 from TKC
WHNMF is between FTT and QV
RFFK is +40,+112 from RHCGQJ
BWQC is +283,+69 from QKWR
SHPFSJ is between BQRM and DCJFWF
QQ is between WBWBTD and MTT
BMKBKT is +18,+150 from RM
JTTQPF is +212,-73 from GC
GG is +179,+195 from BG
FFS is at 10855,16745
VMFM is -264,+110 from BWKNPP
VMFM is +173,-177 from VJTSQT
BV is at 12116,11596
JPDNN is at 10236,10317
QWHBTN is -45,+394 from MCFFNN
FDF is -227,+90 from FRVWPH
VBGH is +167,-380 from PQ
GFWFKN is +205,-158 from QNNNQ
KD is between MGQH and GGKMN
MWCWSN is -142,+71 from BDVSRN
SVKBQT is between RRHVKR and MMMGB
TVGNG is +3,+47 from QGP
BFHTP is +25,-38 from TPC
RHV is at 10427,15868
VD is +128,+191 from PNJNKQ
WCMT is at 10947,16223
HDPP is between MCDW and TJRNT
NWJ is between FJN and MQPFNN
HJPR is at 10457,16230
QHW is -205,-236 from WTMPP
NDGM is -39,-219 from DJQSPK
QWGH is between QJBKB and KGDG
QW is at 11600,11615
CS is at 11265,15863
VSDR is between BG and KMPB
BDQKM is between CD and HRRG
SQ is +5,-150 from VWHSJR
QQWNFP is between PDH and VBGH
WFGT is between NWRHDH and BDVSRN
KGDG is between NR and VFCS
PSHF is -257,+32 from FFPM
WSCM is -173,-187 from DM
GTVN is between GK and FVWB
TVJMK is -148,+34 from MJBQ
VD is -292,+153 from NNSB
GTVNB is -224,-35 from VCSGN
WTMPP is -5,+18 from KQCVWV
KBGWQ is between RNVPFB and VBHRK
KSHDVM is -413,-381 from QRQD
TT is between BGNKPM and QNWKP
MGCPFR is -346,+197 from FRPB
KGV is between QKHP and WBMDRS
HQTVJ is -73,+132 from JMD
QVBTT is -59,+139 from VMFM
PH is between VHJC and JDDHG
PC is +279,-98 from MHDB
RV is between VM and P
NRSVN is +18,+150 from RM
VT is +121,+189 from CH
WQKDT is between TDK and CG
WGMC is +25,-310 from DVM
QJBKB is between MM and FG
WVK is -181,+43 from NCNSNP
HPTCD is between WVC and FQBG
HTF is between VBHRK and BGTG
VBT is between NF and QDCB
WJTF is -82,-81 from GQ
KG is at 11386,14922
PVKWKQ is between DJQSPK and FKNDQ
FMGCMQ is between FMGDR and SRMQ
TK is -142,+37 from QRWKB
FVV is between VRH and FVCB
JKFBR is between M and FNR
BKWDSF is between FWSTJQ and CKSVM
HMM is between VVTW and TCNPHR
HQM is at 10871,11071
MHQM is -12,-88 from KBKNK
G is between RSF and JM
BRSB is between THKTRP and GS
PCSBD is between HSSQG and DMQR
NQG is between TJRBR and HJN
KJT is at 11557,10765
FQSTG is between FDKS and VSDR
JBS is -18,+247 from GSHBBS
SQBF is at 11743,10258
MP is +215,+67 from BNPRP
KN is +139,+81 from KWB
BJC is between PFK and WD
SHNKRQ is between DVSG and QQDPSP
NHKN is between KSGV and HBTNF
GD is between FPGK and HP
QNQV is +89,-139 from GD
BMKBKT is between WV and TGFVQ
QQ is between PRKQM and QTT
HCWHT is -105,-35 from THBMJ
GVVDR is between GFHCG and GRR
DJWPMP is between SRW and JSSVT
PN is -22,+121 from JDG
NHV is between SMMC and CFTN
KGNMVN is at 10649,10485
M is -284,+105 from T
WSKPRS is between JBS and QMCD
FWDKSH is +115,-54 from SKN
MB is between KN and HPQ
CVGJCJ is +164,+214 from HFWRSG
JHSKR is at 10723,15507
MTKNBQ is between TJH and PSSBBD
PHJGSH is +139,+312 from D
TFWG is at 10634,16322
MQ is -299,-25 from WKWBHJ
BHS is at 11865,11440
SMMC is at 11716,14911
GQFGD is between SCKBTW and QRWKB
QRQD is -390,+197 from MH
DF is between NTCSHH and HDNVB
TKNK is at 11217,15120
FTSCFQ is at 11418,16277
RKWFFD is between BRKM and DJJPHF
CKJ is between HWBN and NGGH
VMDMQ is between CMBKND and QQVD
HN is between KJDGMW and WPN
HFCJPD is -139,+322 from VJHJ
SV is +194,+331 from MCP
FHQK is at 11090,16454
NWPWR is between HWFV and DTHFS
VC is between PNFNH and PHJGSH
PWHCH is between PJJ and FTSCFQ
QWVPKP is -231,+159 from SG
MRPMJD is at 10687,11662
VCGMMH is between SP and PM
BDS is between MBRN and PHJ
TWHT is at 11286,14739
VBBH is +183,+204 from K
SQSVR is between JMQQM and RRHVKR
SHNKRQ is between FT and MNFFNC
GVVDR is between SSK and GFHCG
STTR is between NMFN and WJ
JS is -192,+151 from MGWQ
DFS is -44,-49 from SSK
RGDRJ is -61,+61 from KQQR
FC is between HBTNF and KSGV
BR is at 11519,14682
TMN is +57,+272 from PQW
SPVWPP is between NFCF and GGNKHM
RWT is -370,-170 from MQ
NWQD is at 10414,11038
SNTRPK is between GJNHWS and CPRKK
KPG is -169,-177 from FDWDMT
QNMN is -118,-46 from WSCM
KRSF is between QTGMP and RRMD
HDPP is between VBFT and MGWQ
PH is +169,-147 from NFCF
SVNMG is between CVGSR and NRP
KNMVG is +198,+308 from HHB
WQKDT is -80,+10 from CNGWH
WVDTR is +78,+150 from JPDNN
BSBV is +217,-21 from FPDB
MGSW is -208,+149 from RK
CSJSH is between JMD and SPVWPP
PSSBBD is between JVTN and JNFW
TKR is +390,+51 from BHW
WBWBTD is -210,+155 from NSQQBV
FPGK is +193,+145 from GWC
DCDS is between BCMJQ and DVM
S is between C and B
MSNPPW is at 10695,10995
VMBJ is at 11863,11863
WNBDVJ is at 10003,11213
BQRM is between KT and TKP
BCMJQ is +9,-103 from FGJJF
DPP is at 10753,16251
TRGTJ is -218,+173 from MVD
DMSBF is between FWSTJQ and CKSVM
MMGJ is +12,-379 from MPSSMV
TMTKR is +203,-344 from VRH
SS is +85,+96 from CR
FT is between FBBH and CK
MJ is at 10917,16116
KNCGC is between HSFV and BH
JTC is +68,-188 from GMWD
HQTVJ is between VT and RKGPHH
KNDBP is at 11154,15501
BDVSRN is between TJGQVB and MTT
TRPH is between HCN and FHQK
VKHH is +166,+13 from HKWKG
PHDT is between HGVMVG and PS
BFHTP is +25,-38 from QJM
RFP is +164,+214 from HFWRSG
NWPWR is between DTHFS and JDGM
BGC is at 10600,15716
CWBNT is between WD and PFK
QVNC is between CDJHW and GGNKHM
SWNBM is +271,-252 from VW
FVWB is between JN and TWHT
PHDT is between HGVMVG and TDRWB
PVT is at 10829,16211
BWM is at 11322,14780
MPBKVD is between WP and WS
KFPG is between GHW and TMTKR
NN is -68,-32 from BSDQK
WMN is between BM and JTC
PBW is between WSFR and TVFKHS
NRSVN is at 10165,11498
VBT is between GPM and QDCB
DKKHGN is between PRM and QDBVHB
QRQD is -390,+197 from FVC
FR is between RJS and QPMTB
TQKNVQ is between VGCN and QHJMBM
KGK is between FWJ and JRKCJ
FVV is +108,-183 from TSMJK
CRF is at 10646,11188
HCQ is -9,-16 from KGV
DHDFKT is -134,+96 from BVBR
PCSF is between DBN and TVFKHS
FPFP is -110,+3 from CHBPK
GJMV is between QN and QTJSK
BDRNV is at 11472,15436
KFJ is -282,+77 from JJRT
SQDVC is between GG and CQHCMP
VWHSJR is at 10746,16438
MRPMJD is between NPWBQ and WPN
FP is between JFGFMG and QVNJCB
WRSGHJ is +127,+231 from KC
KFNHTN is between MVG and RSNFC
GBGN is +114,-29 from QJHVBS
KWCQRF is -346,-83 from KS
QG is -243,+289 from PGPH
BNQW is at 10690,11102
HN is -208,-82 from RB
TCNPHR is at 11020,15902
RRDRPP is between SVNMG and QPM
JGCFP is -32,+64 from DCRFRV
HH is between BCWH and SSWSD
QNQV is +89,-139 from VPC
VCGMMH is between PM and MQFRTB
FMGCMQ is at 11461,11317
RKK is +81,+302 from NNJ
HNB is -340,-330 from GTTBKS
DFN is +49,+230 from QWSFJM
VFCS is -191,-219 from RV
HJCV is -120,+263 from MQ
RPDWB is between SVKBQT and GSTRD
VB is between BHJ and GH
ST is -83,-131 from KQWKRG
SNCR is -14,-81 from RQVVS
VHKGFM is at 10859,10591
TK is -2,+154 from MSNPPW
MMNN is at 11590,15725
KMPB is -179,-195 from CQHCMP
FC is between PSHF and BWNGSF
FQSTG is between BJC and FDKS
SQDVC is +360,-196 from GTMBPP
RJKDSN is between KH and TGGQRM
FH is between GBGC and QT
RTQD is between GGJTQS and CWBNT
BMMM is between NQVTF and PK
JNF is -28,-129 from FJN
BD is between CNQVHH and DVR
FHVMKM is at 11441,10969
WRHNR is between RTVRTN and WPR
V is -109,-5 from WGKDPG
WRBGDD is +81,+182 from KNCGC
QVNC is between SSPB and MDMBM
JNFW is between WJPJVH and WGJF
SH is between BKQKV and BVGHN
KGK is between HWFV and JRKCJ
TQFWQV is at 11498,15037
VSSK is -53,-30 from DQDDCP
SHVPF is between TVBJC and NC
HPNS is between GFSBFN and RRDRMT
KH is -40,+32 from DV
MW is -8,+148 from MWHDNF
TSVCNR is between HGSBR and DGM
CSFTGN is -80,-120 from SS
VPC is at 10433,10964
KGC is +296,-221 from JWKPMD
JD is +325,+139 from TVCGD
SSWRBJ is +144,-131 from HFCJPD
QS is at 11630,15140
HH is between TKC and QWPJT
FM is at 10506,12023
HTN is +81,-158 from JNFW
FKVH is -179,+15 from CVGSR
GGKMN is -18,-77 from QVRF
FNQQ is +282,-77 from CNNBR
NBJBK is between WJPBTP and CFJR
DCRFRV is +162,-330 from BWDH
KHFJM is between GFKQ and JK
RSF is +63,-261 from SQ
TRD is -11,-38 from WPR
TWCMGT is -133,+63 from RH
MTHQK is between MVG and PD
SWPDK is between CDJBSC and RKFJSK
HCN is at 10976,16114
SMP is between TRPH and TJJ
HNNMW is at 11571,10643
RJTPC is +21,-77 from SH
VSD is at 11129,10673
MHQM is -12,-88 from MVD
GGBQ is between PJQMHV and JTV
MDHCK is +303,-78 from DPP
HQ is +18,-131 from RMGGFT
HJCV is -120,+263 from HCQ
GHBKQ is +30,-42 from WT
TJSQ is -41,+55 from QQG
FMSFJQ is -16,+150 from KNDBP
QPMTB is +269,+173 from TVQJQ
NRP is +179,-15 from JVCMP
PCGW is at 11547,11745
RBNTMQ is at 10805,11177
WFGT is between NWRHDH and CRF
TGGQRM is between PK and MGGR
TTRM is -15,-306 from WNBKB
BV is between HTN and HVRK
JCNRMC is at 10269,10751
GSSHGG is +50,-128 from CPVMS
WKWBHJ is between RNVPFB and VPWT
SHPFSJ is between GDPQS and DCJFWF
DJQK is between GKNWJC and RTHCVP
TTRM is +245,+69 from CNKGNW
HQ is +212,-73 from GC
PT is +279,-98 from MHDB
QNWFKP is between JP and RW
WWSFK is +101,-149 from DVSG
WJPJVH is between PGTGSV and JTNQS
MGCPTT is between GTTBKS and FBBH
JCNRMC is -181,+43 from NCNSNP
TWCMGT is -133,+63 from WGKTW
QKHP is +20,-169 from RFFK
SWNBM is -8,+148 from MWHDNF
FDR is -125,-141 from NVBRTQ
RKGPHH is between HTDVPJ and FFPM
Q is at 10303,15335
DQQHQ is -250,+140 from DND
P is +178,+217 from NHV
KQCVWV is between H and DD
QC is between RPRMBR and GCRQ
KCKJGV is -41,+72 from KQSWBT
WFTV is +40,+126 from NFQR
DMSBF is at 10668,11490
HKGC is at 10343,16429
PPD is between GKG and DTQMKC
BRB is at 11044,11157
KNMVG is between RB and RTQD
KB is between FRDDKQ and GQVM
PW is between PWGCG and CV
BSDPT is between HCBJTH and WCMBT
DFNFB is +44,+141 from QGP
NWFP is -116,-331 from QW
VD is between SRJ and RWK
WJPJVH is between JTNQS and CK
GRR is between MW and CSJSH
VFGFJQ is between BM and GV
KP is +106,+35 from TJRNT
JWKPMD is -250,-145 from TMBSGC
JHNRPV is at 10691,16114
RKCJRG is between WTKGKR and KVF
JF is at 10999,11126
BSD is between MV and GBHHB
MN is at 10598,16340
CKJ is between KFB and HKD
VBGTK is +241,-259 from PSR
WT is -60,+27 from QRTVKM
PSMF is -251,-299 from GKNWJC
SVSC is between F and HGMDT
VDQQCG is between PJ and CNNCJN
RQVVS is -138,-196 from PWHCH
PMHPP is between NG and GVWRP
TJJ is +352,-315 from VNC
BNPRP is at 10694,15683
MGCPTT is +11,-88 from JVT
W is between NH and MKC
PQ is at 11361,16700
PCWSM is between MVMWFC and VKFT
QVBTT is -59,+139 from DCDS
BHS is between TJH and NB
VMSF is +243,-289 from KHVMD
NQG is between DVRPW and TVQJQ
NNJ is between VPWT and RNVPFB
VCSGN is between VBFT and WVSS
HQM is between MGSW and DDTJ
GFD is +18,+12 from SSHG
TRKQKM is -27,+17 from VJRD
HPTCD is between WVC and BMDHB
BDRHS is between HFCVQ and NCQPR
BNQW is between DWT and FFPHB
BKWDSF is -8,-64 from WSFR
KC is between VMK and CTRPBF
CCVVNG is +241,-259 from PSR
RPDWB is between GSTRD and RSGR
NMCJ is between QGJ and PKTJFH
FH is +5,-187 from PF
QMCD is +76,-262 from HJPR
STTR is between SM and WJ
SSHG is +38,+14 from WGSNP
QTGMP is between SN and HHB
DHDFKT is -134,+96 from CTWJP
QHJMBM is at 11178,14907
JTC is between SBFWDN and KSNJMN
FPK is -66,-131 from QF
BRB is between DBN and TVFKHS
NRR is -109,-143 from RFP
GGPN is -314,+29 from JPQMP
RRKHP is -250,+28 from MDMBM
RNRV is at 11525,15469
FHVMKM is -210,+155 from NSQQBV
BDS is at 10412,11438
GQ is between JNF and FQ
SSWSD is -11,+182 from SSJS
KFPG is between NHC and RDVW
J is +226,+128 from GFGGN
CDJBSC is at 11068,11568
VFQVSH is between PJ and CNNCJN
TQSCBF is between JHVRTK and FVC
BKQKV is between JS and RKWFFD
CRQD is +97,+26 from MK
PJG is +68,-204 from GCFRJ
PSMF is between VBPR and GV
NC is between TQT and KQQR
VMDMQ is between GVQ and BFRDJ
WJN is between FNQQ and JJRT
VJJPS is +11,-88 from JVT
KS is at 10644,10571
NWJ is between WGMC and CCVVNG
KBKNK is between TSVCNR and GS
GSHBBS is at 10285,15669
RQVF is +340,-49 from DVR
SHVPF is between TVBJC and KM
GKG is between TJSQ and GJC
NTCSHH is between MN and TFWG
GCM is +234,-241 from WTKGKR
QRTVKM is at 11100,10875
WV is -60,+19 from FPK
FVCB is -203,+344 from GHW
GSNKTW is +104,+88 from GQSM
DMQR is -86,-57 from BPMND
PVKWKQ is at 10471,12002
QJD is +179,+141 from MV
THBMJ is between QN and QTJSK
HK is at 11969,10467
QDSR is between BGJJRG and MCFFNN
B is between WPJDKT and BQP
TTRM is -15,-306 from CPRKK
RCDJDF is +193,-110 from S
MQTD is between MRPMJD and SD
KJ is at 10791,15483
BC is -66,-28 from SFTBR
TQSCBF is between FTM and RPDWB
CCRPG is at 11436,15240
MM is -43,-99 from V
PN is between GBSB and DG
GSSHGG is between QTKF and JBFF
HFCVQ is at 10838,12259
QC is between JQFR and FDWQBC
NR is between TQFWQV and VK
PGTGSV is between SFF and RWQJKK
RRDRMT is -7,-17 from TQ
FJBS is -211,+33 from CPVMS
MJPQ is +121,+189 from CH
NH is between N and ST
WGSNP is -304,+204 from PSVGP
WTBKW is -122,-163 from CS
HNKK is at 10216,11960
WRSGHJ is +127,+231 from VS
TN is +315,+102 from FTFHJ
RGDRJ is between VMK and CTRPBF
KGRJG is at 10246,11592
BPMND is between GV and BM
WRHNR is between RRWNC and TQ
GGFP is between VTSDN and CVQ
DVN is -8,-43 from CD
RRKFJ is between QNWFKP and SNCR
TRD is between PGPH and VMSF
FCJJB is -145,-157 from MNRDMC
CPJTND is between JQFR and FDWQBC
GWWJK is between VP and SV
HGMDT is -102,+220 from KMWPD
FP is at 11837,11402
GFKQ is between GH and BHJ
QVNC is between SSPB and MTKNBQ
WNBKB is between SP and TN
DMDHT is between CMB and R
CFJR is between GCRQ and RPRMBR
MJBQ is between PTTG and TWV
WWMN is between GWWJK and TBDQS
MKC is -190,+150 from TVJMK
CFTN is between KG and QS
KD is at 11891,10348
QPM is -314,+29 from JPQMP
PBDC is between JFGFMG and QVNJCB
TQT is between PSMF and SC
BNNJRB is between MDMBM and PPD
PVR is at 9808,11734
PMB is between CSFTGN and QHW
TQSCBF is between MJWNWJ and MR
SBFWDN is -105,-14 from DBMK
JVTN is -81,+158 from HVRK
WRBGDD is +81,+182 from RQHRM
TGFVQ is -198,+165 from VSSK
GTVNB is -50,-72 from PMRQBQ
GCFRJ is +85,-144 from PMB
NGGH is -98,+216 from QDBVHB
QRJV is -67,-111 from KJDGMW
RWQJKK is between RSGR and CVQ
NJGKC is +115,-54 from SKN
PWP is -149,-228 from SSHG
FSFD is +32,-146 from HGSBR
RBNTMQ is -250,-145 from TMBSGC
DQQSCS is -71,+27 from FR
NMFN is -264,+110 from BWKNPP
CPJTND is at 10993,10986
MF is -176,-131 from CM
QWPJT is +259,-13 from TVNMD
QPM is between CMBKND and QQVD
GVPJP is between SFF and FGMKF
WJTF is -147,-140 from FCRK
CRQD is +97,+26 from MTT
PJQMHV is between JD and NMMT
PVQFNN is +3,+47 from QGP
PTTG is between HMM and BGC
HT is -102,-303 from VC
PNFNH is -3,+284 from PJG
RMF is between PVT and WCMT
MQTD is between SD and MTHQK
VFQVSH is between STCHNK and MR
BDQKM is between TGN and JFC
RCRSW is +123,-36 from NBJBK
RJKDSN is -174,+28 from GN
BFRDJ is +128,+191 from PNJNKQ
PBDC is between MSPCM and BQHR
CM is at 10836,11441
GQSM is between VGS and QWVPKP
NVBRTQ is +18,-70 from DTJTB
TRGTJ is -218,+173 from FMTVR
HDNVB is between Q and NN
GBHHB is -179,-141 from GTD
RKK is +81,+302 from KGWHTW
WK is between QG and KHVMD
DVRPW is -269,-173 from RJS
MVGR is between GBGN and WFTV
DTJTB is -22,+121 from JDG
RRWNC is +7,+17 from GFSBFN
GFGGN is at 10934,14574
SJC is between RCRSW and TKP
WFRHD is +208,-149 from DDTJ
NJ is +258,+288 from DF
MCDW is -106,-35 from MNRDMC
HD is -143,-190 from HWDF
HCBJTH is between KSNJMN and SBFWDN
TJVVSF is -415,+104 from BC
MMVHNT is between MPBKVD and JK
MH is between FTT and QV
VBHRK is between WW and SG
JBFF is at 10255,10217
QNWKP is -113,+152 from QTT
SGBQQR is between BQHR and PN
NMCJ is at 10909,12347
MVMWFC is +315,+102 from FTFHJ
HCMVJN is -32,-127 from HWFV
CSCJH is between MB and KMDNK
PVR is between CNNBR and KFJ
QKWR is at 10577,15923
MDSV is between PQFVG and CP
MVGR is between SVSC and DGNNJ
GGFP is between KRSF and VTSDN
JTTQPF is between SRTHK and HPFR
PTCTN is between BQSS and KGD
TMN is +57,+272 from VB
KSMQCQ is -37,+29 from KTM
";

    let mut known: HashMap<String, (i64, i64)> = HashMap::new();
    let mut pending: Vec<Vec<&str>> = Vec::new();

    for line in _input2.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();

        match words[2] {
            "at" => {
                let parts: Vec<&str> = words[3].split(',').collect();
                let x: i64 = parts[0].parse().unwrap();
                let y: i64 = parts[1].parse().unwrap();

                known.insert(words[0].to_string(), (x, y));
            }
            "between" => {
                pending.push(words);
            }
            _ => {
                pending.push(words);
                // let parts: Vec<&str> = words[2].split(',').collect();
                // let x: i64 = parts[0].parse().unwrap();
                // let y: i64 = parts[1].parse().unwrap();
            }
        }
    }

    loop {
        let before = known.len();

        for p in &pending {
            match p[2] {
                "between" => {
                    if let (Some(a), Some(b)) = (known.get(p[3]), known.get(p[5])) {
                        let mid = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
                        known.insert(p[0].to_string(), mid);
                    }
                }
                _ => {
                    if let Some(base) = known.get(p[4]) {
                        let parts: Vec<&str> = p[2].split(',').collect();
                        let dx: i64 = parts[0].parse().unwrap();
                        let dy: i64 = parts[1].parse().unwrap();
                        let pos = (base.0 + dx, base.1 + dy);
                        known.insert(p[0].to_string(), pos);
                    }
                }
            }
        }

        if known.len() == before {
            break;
        }
    }

    println!("{:?}", known.get("SHOVEL"));
}

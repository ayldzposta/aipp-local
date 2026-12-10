"""Shared strict source inventory for evidence producer and consumer."""
import hashlib
import re

def release_stage(version):
    m = re.fullmatch(r"0\.1\.29-rc\.7\.2\.5\.([1-9][0-9]*)", version)
    if m: return int(m.group(1))
    if version.startswith("0.1.29-rc.7.2.5."): raise ValueError("invalid stage version")
    return 0

def source_paths(root):
    patterns = ('src/*.rs','examples/*.rs','tests/*.rs','tests/*.tsv','conformance/*.c','conformance/*.py','conformance/*.json','conformance/source/*.aipp','conformance/*.csv','conformance/baseline/*')
    paths = {root/'Cargo.toml',root/'Cargo.lock',root/'verify.sh'}
    for pattern in patterns:
        paths.update(root.glob(pattern))
    # All historical verification scripts are included, not a duplicated version list.
    paths.update(p for p in root.glob('verify-local*.sh') if re.fullmatch(r'verify-local[0-9]+\.sh',p.name))
    # Required historical scripts cannot silently disappear from a fresh manifest.
    if (root/'conformance/atomic_gate.py').is_file():
        required = ('2720','28','281','282','283','284','285','286','291','292','293','294','295','2951','296','2971','2972','29721','29722','29723','29724','29725','297251','297252','297253','297254','297255','2972551','297256','297257','297258','297259','2972510','2972511','2972512','2972513','2972514','2972515','2972516','2972517','2972518','2972519','2972520','2972521','2972522','2972523','2972524','2972525','2972526','2972527','2972528','2972529','2972530','2972531','2972532','2972533','2972534','2972535','2972536','2972537','29725371','2972538','2972539','29725391','2972540','2972541','2972542','2972543','2972544','2972545','29725451','2972546','29725461','2972547','2972548','2972549','2972550','2972551','2972552','2972553','2972554','2972555','2972556')
        paths.update(root/('verify-local'+v+'.sh') for v in required)
        version = re.search(r'^version\s*=\s*"0\.1\.29-rc\.([0-9.]+)"', (root/'Cargo.toml').read_text(), re.M)
        if not version:
            raise ValueError('unsupported release version')
        paths.add(root/('verify-local29'+version.group(1).replace('.','')+'.sh'))
    stage = 0
    if (root/'conformance/atomic_gate.py').is_file():
        stage = release_stage(release_version(root))
    for minimum, names, doc in (
        (50, ('FSS.lean','lean-toolchain','check.sh'), 'FSS2972550.md'),
        (51, ('CRP.lean','check-crp.sh'), 'CRP2972551.md'),
        (52, ('LCP.lean','check-lcp.sh'), 'LCP2972552.md'),
        (53, ('RSP.lean','check-rsp.sh'), 'RSP2972553.md'),
        (54, ('RAP.lean','check-rap.sh'), 'RAP2972554.md'),
        (55, ('ATP.lean','check-atp.sh'), 'ATP2972555.md'),
        (56, ('ifa-manifest.json','check-ifa.sh','ifa_audit.py','ifa_audit_test.py'), 'IFA2972556.md'),
    ):
        if stage >= minimum or (root/'formal'/names[0]).exists():
            paths.update(root/'formal'/n for n in names)
            paths.add(root/'docs'/doc)
    if stage >= 57:
        paths.update((root/'docs/ECR4_2972557.md', root/'docs/ECR3_2972549.json'))
    if stage >= 58:
        paths.update((root/'docs/PCR2972558.md', root/'tests/pcr2972558.rs', root/'conformance/PCR_2972558.json', root/'verify-local2972557.sh'))
    if stage >= 59:
        paths.update((root/'docs/LCC2972559.md', root/'tests/lcc2972559.rs', root/'conformance/LCC_2972559.json', root/'verify-local2972558.sh'))
    if stage >= 60:
        paths.update((root/'docs/PRC2972560.md', root/'tests/prc2972560.rs', root/'conformance/PRC_2972560.json', root/'conformance/LCC_ACCEPTANCE_2972559.json', root/'verify-local2972559.sh'))
    if stage >= 61:
        paths.update((root/'docs/TRC2972561.md', root/'tests/trc2972561.rs', root/'conformance/TRC_2972561.json', root/'conformance/PRC_ACCEPTANCE_2972560.json', root/'verify-local2972560.sh'))
    if stage >= 62:
        paths.update((root/'docs/ARC2972562.md', root/'tests/arc2972562.rs', root/'conformance/ARC_2972562.json', root/'conformance/TRC_ACCEPTANCE_2972561.json', root/'verify-local2972561.sh'))
    if stage >= 63 or (root/'formal/CFA.lean').exists() or ((root/'conformance/atomic_gate.py').is_file() and release_version(root).endswith('.7.2.5.63')):
        paths.update(root/n for n in ('formal/CFA.lean','formal/check-cfa.sh','formal/cfa_audit.py','formal/cfa-manifest.json','docs/CFA2972563.md','conformance/CFA_2972563.json','conformance/ARC_ACCEPTANCE_2972562.json','verify-local2972562.sh'))
    if (root/'conformance/ECR5_2972564.json').is_file():
        paths.update(root/n for n in ('docs/ECR5_2972564.md','verify-local2972563.sh','conformance/ecr5_assessment.py','conformance/ecr5_assessment_test.py'))
    if stage >= 65:
        paths.update(root/n for n in ('formal/CTR.lean','formal/check-ctr.sh','formal/ctr-manifest.json','formal/ctr_audit.py','docs/CTR2972565.md','tests/ctr2972565.rs','conformance/CTR_2972565.json','conformance/ECR5_ACCEPTANCE_2972564.json','conformance/ctr_assessment.py'))
    if stage >= 64:
        paths.update(root/n for n in ('conformance/CFA_ACCEPTANCE_2972563.json','docs/ECR5_2972564.md','conformance/ecr5_assessment.py','conformance/ecr5_assessment_test.py'))
    if stage >= 65:
        paths.update(root/n for n in ('formal/ctr-manifest.json','formal/ctr_audit.py','formal/ctr_audit_test.py','conformance/ctr_fix1.py','conformance/ctr_fix1_test.py','conformance/CTR_LOCAL_ACCEPTANCE_2972565.json','docs/CTR_FIX1.md','docs/ECR3_2972549.md','conformance/CTR_HISTORICAL_INVENTORY_2972565.json'))
    if stage >= 66:
        paths.update(root/n for n in ('formal/IRA.lean','formal/check-ira.sh','formal/ira-manifest.json','formal/ira_audit.py','formal/ira_audit_test.py','docs/IRA2972566.md','tests/ira2972566.rs','conformance/ira_assessment.py','conformance/ira_assessment_test.py','conformance/IRA_2972566.json','conformance/CTR_FIX1_ACCEPTANCE_2972565.json','verify-local2972566.sh'))
    if stage >= 67:
        paths.update(root/n for n in ('formal/HAC.lean', 'formal/check-hac.sh', 'formal/hac-manifest.json', 'formal/hac_audit.py', 'formal/hac_audit_test.py', 'docs/HAC2972567.md', 'tests/hac2972567.rs', 'conformance/hac_assessment.py', 'conformance/hac_assessment_test.py', 'conformance/HAC_2972567.json', 'conformance/IRA_ACCEPTANCE_2972566.json', 'verify-local2972567.sh'))
    if stage >= 68:
        paths.update(root/n for n in ('formal/ELC.lean','formal/check-elc.sh','formal/elc-manifest.json','formal/elc_audit.py','formal/elc_audit_test.py','docs/ELC2972568.md','tests/elc2972568.rs','conformance/elc_assessment.py','conformance/elc_assessment_test.py','conformance/ELC_2972568.json','conformance/HAC_FIX1_ACCEPTANCE_2972567.json','verify-local2972568.sh'))
    if stage >= 69:
        paths.update(root/n for n in ('formal/FLP.lean','formal/check-flp.sh','formal/flp-manifest.json','formal/flp_audit.py','formal/flp_audit_test.py','docs/FLP2972569.md','tests/flp2972569.rs','conformance/flp_assessment.py','conformance/flp_assessment_test.py','conformance/FLP_2972569.json','conformance/ELC_ACCEPTANCE_2972568.json','verify-local2972569.sh'))
    if stage >= 70:
        paths.update(root/n for n in ("docs/ECR6_2972570.md","conformance/ECR6_2972570.json","conformance/FLP_ACCEPTANCE_2972569.json","conformance/ecr6_assessment.py","conformance/ecr6_assessment_test.py","verify-local2972570.sh"))
    if stage >= 71:
        paths.update(root/n for n in ('formal/CPR.lean','formal/check-cpr.sh','formal/cpr-manifest.json','formal/cpr_audit.py','formal/cpr_audit_test.py','docs/CPR2972571.md','tests/cpr2972571.rs','conformance/CPR_2972571.json','conformance/ECR6_ACCEPTANCE_2972570.json','conformance/cpr_assessment.py','conformance/cpr_assessment_test.py','verify-local2972571.sh'))
    if stage >= 72:
        paths.update(root/n for n in ('formal/URO.lean', 'formal/check-uro.sh', 'formal/uro-manifest.json', 'formal/uro_audit.py', 'formal/uro_audit_test.py', 'docs/URO2972572.md', 'tests/uro2972572.rs', 'conformance/URO_2972572.json', 'conformance/CPR_ACCEPTANCE_2972571.json', 'conformance/uro_assessment.py', 'conformance/uro_assessment_test.py', 'verify-local2972572.sh'))
    if stage >= 73:
        paths.update(root/n for n in ('formal/ILC.lean','formal/check-ilc.sh','formal/ilc-manifest.json','formal/ilc_audit.py','formal/ilc_audit_test.py','docs/ILC2972573.md','tests/ilc2972573.rs','conformance/ILC_2972573.json','conformance/URO_FIX1_ACCEPTANCE_2972572.json','conformance/ilc_assessment.py','conformance/ilc_assessment_test.py','verify-local2972573.sh'))
    if stage >= 74:
        paths.update(root/n for n in ('formal/AFR.lean','formal/check-afr.sh','formal/afr-manifest.json','formal/afr_audit.py','formal/afr_audit_test.py','docs/AFR2972574.md','tests/afr2972574.rs','conformance/AFR_2972574.json','conformance/ILC_FIX1_ACCEPTANCE_2972573.json','conformance/afr_assessment.py','conformance/afr_assessment_test.py','verify-local2972574.sh'))
    if stage >= 75:
        paths.update(root/n for n in ('formal/TCR.lean','formal/check-tcr.sh','formal/tcr-manifest.json','formal/tcr_audit.py','formal/tcr_audit_test.py','docs/TCR2972575.md','tests/tcr2972575.rs','conformance/TCR_2972575.json','conformance/AFR_ACCEPTANCE_2972574.json','conformance/tcr_assessment.py','conformance/tcr_assessment_test.py','verify-local2972575.sh'))
    if stage >= 76:
        paths.update(root/n for n in ('formal/PLR.lean','formal/check-plr.sh','formal/plr-manifest.json','formal/plr_audit.py','formal/plr_audit_test.py','docs/PLR2972576.md','tests/plr2972576.rs','conformance/PLR_2972576.json','conformance/TCR_ACCEPTANCE_2972575.json','conformance/plr_assessment.py','conformance/plr_assessment_test.py','verify-local2972576.sh'))
    if stage >= 77:
        paths.update(root/n for n in ("docs/ECR7_2972577.md","conformance/ECR7_2972577.json","conformance/PLR_FIX1_ACCEPTANCE_2972576.json","conformance/ecr7_assessment.py","conformance/ecr7_assessment_test.py","verify-local2972577.sh"))
    if stage >= 78:
        paths.update(root/n for n in ('formal/PRB.lean','formal/check-prb.sh','formal/prb-manifest.json','formal/prb_audit.py','formal/prb_audit_test.py','docs/PRB2972578.md','tests/prb2972578.rs','conformance/PRB_2972578.json','conformance/ECR7_ACCEPTANCE_2972577.json','conformance/prb_assessment.py','conformance/prb_assessment_test.py','verify-local2972578.sh'))
    if stage >= 79:
        paths.update(root/n for n in ('formal/MIO.lean','formal/check-mio.sh','formal/mio-manifest.json','formal/mio_audit.py','formal/mio_audit_test.py','docs/MIO2972579.md','tests/mio2972579.rs','conformance/MIO_2972579.json','conformance/PRB_ACCEPTANCE_2972578.json','conformance/mio_assessment.py','conformance/mio_assessment_test.py','verify-local2972579.sh'))
    if stage >= 80:
        paths.update(root/n for n in ('formal/ECFR.lean','formal/check-ecfr.sh','formal/ecfr-manifest.json','formal/ecfr_audit.py','formal/ecfr_audit_test.py','docs/ECFR2972580.md','tests/ecfr2972580.rs','conformance/ECFR_2972580.json','conformance/MIO_FIX1_ACCEPTANCE_2972579.json','conformance/ecfr_assessment.py','conformance/ecfr_assessment_test.py','verify-local2972580.sh'))
    if stage >= 81:
        paths.update(root/n for n in ('formal/RTR.lean','formal/check-rtr.sh','formal/rtr-manifest.json','formal/rtr_audit.py','formal/rtr_audit_test.py','docs/RTR2972581.md','tests/rtr2972581.rs','conformance/RTR_2972581.json','conformance/ECFR_FIX1_ACCEPTANCE_2972580.json','conformance/rtr_assessment.py','conformance/rtr_assessment_test.py','verify-local2972581.sh'))
    if stage >= 82:
        paths.update(root/n for n in ('docs/ECR8_2972582.md','conformance/ECR8_2972582.json','conformance/RTR_FIX1_ACCEPTANCE_2972581.json','conformance/ecr8_assessment.py','conformance/ecr8_assessment_test.py','verify-local2972582.sh'))
    if stage >= 83:
        paths.update(root/n for n in ("formal/KDG.lean","formal/kdg_audit.py","formal/kdg_audit_test.py","conformance/KDG_2972583.json","conformance/ECR8_ACCEPTANCE_2972582.json","conformance/kdg_assessment.py","docs/KDG2972583.md","verify-local2972583.sh"))
    if stage >= 84:
        paths.update(root/n for n in ("formal/FNR.lean","formal/fnr_audit.py","formal/fnr_audit_test.py","docs/FNR2972584.md","conformance/FNR_2972584.json","conformance/KDG_FIX1_ACCEPTANCE_2972583.json","conformance/fnr_assessment.py","verify-local2972584.sh"))
    if stage >= 85:
        paths.update(root/n for n in ("docs/FCR2972585.md","conformance/FCR_2972585.json","conformance/FNR_FIX1_ACCEPTANCE_2972584.json","conformance/fcr_assessment.py","conformance/fcr_assessment_test.py","verify-local2972585.sh"))
    if stage >= 86:
        paths.update(root/n for n in ("docs/ECR9_2972586.md","conformance/ECR9_2972586.json","conformance/FCR_ACCEPTANCE_2972585.json","conformance/ecr9_assessment.py","conformance/ecr9_assessment_test.py","verify-local2972586.sh"))
    if stage >= 87:
        paths.update(root/n for n in ("formal/mcb_audit.py","formal/mcb_audit_test.py","docs/MCB2972587.md","tests/mcb2972587.rs","conformance/MCB_2972587.json","conformance/ECR9_ACCEPTANCE_2972586.json","conformance/mcb_assessment.py","verify-local2972587.sh"))
    if stage >= 88:
        paths.update(root/n for n in ("formal/ftc/FTC.lean","formal/ftc_audit.py","formal/ftc_mutations.py","docs/FTC2972588.md","conformance/FTC_2972588.json","conformance/MCB_ACCEPTANCE_2972587.json","conformance/ftc_assessment.py","verify-local2972588.sh"))
    if stage >= 89:
        paths.update(root/n for n in ("formal/fts/FTS.lean","formal/fts_audit.py","docs/FTS2972589.md","conformance/FTS_2972589.json","conformance/FTC_ACCEPTANCE_2972588.json","conformance/fts_assessment.py","verify-local2972589.sh"))
    if stage >= 90:
        paths.update(root/n for n in ("formal/mcb_mio/MCBMIO.lean","formal/mcb_mio_audit.py","docs/MCB_MIO2972590.md","tests/mcb_mio2972590.rs","conformance/MCB_MIO_2972590.json","conformance/FTS_FIX2_ACCEPTANCE_2972589.json","conformance/mcb_mio_assessment.py","verify-local2972590.sh"))
    if stage >= 119:
        paths.update(root/n for n in ('formal/prp/PRP.lean', 'formal/prp/requirements.json', 'formal/prp/PRC2_ACCEPTANCE.json', 'formal/prp_audit.py', 'tests/prp29725119.rs', 'PRP-CANDIDATE.md', 'audit-history/aiplus-evidence-29725118.zip', 'conformance/PRP_PHASE_A_29725119.json', 'conformance/PRP_PHASE_A_29725119.log', 'conformance/PRP_29725119.json', 'docs/PRP29725119.md', 'formal/prp_extended_audit.py', 'formal/prp_extended_audit_test.py', 'verify-local29725119.sh'))
    if stage >= 118:
        paths.update(root/n for n in ('formal/prc2/PRC2.lean', 'formal/prc2/probe.rs', 'formal/prc2/requirements.json', 'formal/prc2/UDC_ACCEPTANCE.json', 'formal/prc2_audit.py', 'formal/prc2_extended_audit.py', 'formal/prc2_extended_audit_test.py', 'docs/PRC229725118.md', 'verify-local29725118.sh', 'audit-history/aiplus-evidence-29725117.zip', 'conformance/PRC2_PHASE_A_29725118.json', 'conformance/PRC2_PHASE_A_29725118.log', 'conformance/PRC2_29725118.json', 'PRC2-CANDIDATE.md', 'PRC2-FIX1-NOTES.md', 'PRC2-FIX2-NOTES.md'))
    if stage >= 117:
        paths.update(root/n for n in ('formal/udc/UDC.lean', 'formal/udc_audit.py', 'formal/udc_extended_audit.py', 'formal/udc_extended_audit_test.py', 'docs/UDC29725117.md', 'verify-local29725117.sh', 'audit-history/aiplus-evidence-29725116.zip', 'conformance/UDC_PHASE_A_29725117.json', 'conformance/UDC_PHASE_A_29725117.log', 'conformance/UDC_29725117.json', 'UDC-CANDIDATE.md'))
    if stage >= 116:
        paths.update(root/n for n in ('formal/urc/URC.lean', 'formal/urc_audit.py', 'formal/urc_audit_test.py', 'formal/urc_extended_audit.py', 'formal/urc_extended_audit_test.py', 'docs/URC29725116.md', 'verify-local29725116.sh', 'audit-history/aiplus-evidence-29725115.zip', 'conformance/URC_PHASE_A_29725116.json', 'conformance/URC_PHASE_A_29725116.log', 'conformance/URC_29725116.json', 'URC-CANDIDATE.md'))
    if stage >= 115:
        paths.update(root/n for n in ('formal/crc/CRC.lean', 'formal/crc_audit.py', 'formal/crc_audit_test.py', 'formal/crc_extended_audit.py', 'formal/crc_extended_audit_test.py', 'docs/CRC29725115.md', 'verify-local29725115.sh', 'audit-history/aiplus-evidence-29725114.zip', 'conformance/CRC_PHASE_A_29725115.json', 'conformance/CRC_PHASE_A_29725115.log', 'conformance/CRC_29725115.json', 'CRC-CANDIDATE.md'))
    if stage >= 114:
        paths.update(root/n for n in ('formal/cre/CRE.lean', 'formal/cre_audit.py', 'formal/cre_audit_test.py', 'formal/cre_private_audit.py', 'formal/cre_private_audit_test.py', 'docs/CRE29725114.md', 'verify-local29725114.sh', 'audit-history/aiplus-evidence-29725113.zip', 'conformance/CRE_PHASE_A_29725114.json', 'conformance/CRE_PHASE_A_29725114.log', 'conformance/CRE_29725114.json', 'CRE-CANDIDATE.md'))
    if stage >= 113:
        paths.update(root/n for n in ("formal/cru/CRU.lean","formal/cru_audit.py","formal/cru_audit_test.py","docs/CRU29725113.md","verify-local29725113.sh","audit-history/aiplus-evidence-29725112.zip"))
    if stage >= 112:
        paths.update(root/n for n in ("formal/csg/CSG.lean","formal/csg_audit.py","formal/csg_audit_test.py","docs/CSG29725112.md","verify-local29725112.sh"))
    if stage >= 111:
        paths.update(root/n for n in ("formal/dge/DGE.lean","formal/dge_audit.py","formal/dge_audit_test.py","docs/DGE29725111.md","verify-local29725111.sh"))
    if stage >= 110:
        paths.update(root/n for n in ("formal/idg/IDG.lean","formal/idg_audit.py","formal/idg_audit_test.py","docs/IDG29725110.md","verify-local29725110.sh"))
    if stage >= 109:
        paths.update(root/n for n in ("formal/dcp/DCP.lean","formal/dcp_audit.py","formal/dcp_audit_test.py","docs/DCP29725109.md","verify-local29725109.sh"))
    if stage >= 108:
        paths.update(root/n for n in ("formal/gld/GLD.lean","formal/gld_audit.py","formal/gld_audit_test.py","docs/GLD29725108.md","verify-local29725108.sh"))
    if stage >= 107:
        paths.update(root/n for n in ("formal/mlc/MLC.lean","formal/mlc_audit.py","formal/mlc_audit_test.py","docs/MLC29725107.md","verify-local29725107.sh"))
    if stage >= 106:
        paths.update(root/n for n in ("conformance/vih.py","conformance/vih_test.py","docs/VIH29725106.md","verify-local29725106.sh"))
    if stage >= 105:
        paths.update(root/n for n in ("conformance/ecr12_assessment.py","conformance/ecr12_assessment_test.py","docs/ECR12_29725105.md","verify-local29725105.sh"))
    if stage >= 104:
        paths.update(root/n for n in ("formal/lrc_audit.py","formal/lrc_audit_test.py","tests/lrc29725104.rs","docs/LRC29725104.md","verify-local29725104.sh"))
    if stage >= 103:
        paths.update(root/n for n in ("conformance/fcr2_assessment.py","conformance/fcr2_assessment_test.py","conformance/FCR2_29725103.json","docs/FCR2_29725103.md","verify-local29725103.sh"))
    if stage >= 102:
        paths.update(root/n for n in ("formal/fnr3_audit.py","formal/fnr3_audit_test.py","docs/FNR3_29725102.md","verify-local29725102.sh",'formal/fnr3/ewr.lean','formal/fnr3/mit.lean','formal/fnr3/mlr.lean','formal/fnr3/lcp98.lean','formal/fnr3/lip99.lean'))
    if stage >= 101:
        paths.update(root/n for n in ("formal/kdg3_audit.py","formal/kdg3_audit_test.py","docs/KDG3_29725101.md","verify-local29725101.sh"))
    if stage >= 100:
        paths.update(root/n for n in ("docs/ECR11_2972600.md","verify-local29725100.sh"))
    if stage >= 99:
        paths.update(root/n for n in ('formal/lip99/LIP.lean','formal/lip99_audit.py','formal/lip99_audit_test.py','docs/LIP2972599.md','conformance/LIP_2972599.json','verify-local2972599.sh'))
    if stage >= 98:
        paths.update(root/n for n in ('formal/lcp98/LCP.lean', 'formal/lcp98_audit.py', 'formal/lcp98_audit_test.py', 'docs/LCP2972598.md', 'conformance/LCP_2972598.json', 'verify-local2972598.sh'))
    if stage >= 97:
        paths.update(root/n for n in ('formal/mlr/MLR.lean','formal/mlr_audit.py','formal/mlr_audit_test.py','tests/mlr2972597.rs','docs/MLR2972597.md','conformance/MLR_2972597.json','verify-local2972597.sh'))
    if stage >= 96:
        paths.update(root/n for n in ('formal/mit/MIT.lean', 'formal/mit_audit.py', 'formal/mit_audit_test.py', 'tests/mit2972596.rs', 'docs/MIT2972596.md', 'conformance/MIT_2972596.json', 'verify-local2972596.sh'))
    if stage >= 95:
        paths.update(root/n for n in ('formal/ewr/EWR.lean','formal/ewr_audit.py','formal/ewr_audit_test.py','tests/ewr2972595.rs','docs/EWR2972595.md','conformance/EWR_2972595.json','verify-local2972595.sh'))
    if stage >= 94:
        paths.update(root/n for n in ('formal/fnr2_audit.py', 'formal/fnr2_audit_test.py', 'conformance/FNR2_2972594.json', 'docs/FNR2_2972594.md', 'verify-local2972594.sh', 'formal/fnr2/ftc.lean', 'formal/fnr2/fts.lean', 'formal/fnr2/mcb_mio.lean', 'formal/fnr2/mcb_ecfr.lean'))
    if stage >= 93:
        paths.update(root/n for n in ('formal/kdg2_audit.py', 'formal/kdg2_audit_test.py', 'conformance/KDG2_2972593.json', 'docs/KDG2_2972593.md', 'verify-local2972593.sh'))
    if stage >= 92:
        paths.update(root/n for n in ("docs/ECR10_2972592.md","conformance/ECR10_2972592.json","conformance/MCB_ECFR_ACCEPTANCE_2972591.json","conformance/ecr10_assessment.py","conformance/ecr10_assessment_test.py","verify-local2972592.sh"))
    if stage >= 91:
        paths.update(root/n for n in ("formal/mcb_ecfr/MCBECFR.lean","formal/mcb_ecfr_audit.py","docs/MCB_ECFR2972591.md","tests/mcb_ecfr2972591.rs","conformance/MCB_ECFR_2972591.json","conformance/MCB_MIO_ACCEPTANCE_2972590.json","conformance/mcb_ecfr_assessment.py","verify-local2972591.sh"))
    for p in paths:
        if not p.is_file() or p.is_symlink() or any((root/a).is_symlink() for a in p.relative_to(root).parents):
            raise ValueError('invalid source inventory entry: '+str(p))
    return sorted(paths)

def source_hashes(root):
    return {p.relative_to(root).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in source_paths(root)}

def validate_source_hashes(root, observed):
    expected = source_hashes(root)
    if set(observed)!=set(expected):
        raise ValueError('source manifest incomplete or unexpected')
    if observed!=expected:
        raise ValueError('source hash mismatch')

def release_version(root):
    """Single current version from the package manifest, checked against lockfile."""
    pattern = r'^version\s*=\s*"(0\.1\.29-rc\.[0-9.]+)"\s*$'
    manifest = re.findall(pattern, (root/'Cargo.toml').read_text(), re.M)
    lock = re.findall(pattern, (root/'Cargo.lock').read_text(), re.M)
    if len(manifest)!=1 or lock!=manifest:
        raise ValueError('release version mismatch')
    return manifest[0]

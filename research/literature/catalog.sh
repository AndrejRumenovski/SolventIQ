#!/usr/bin/env bash
set -eu
{
echo 'url,source,attribution,title_or_topic,scope,observation_rows,terms,notes'
jq -r '.resultList.result[]|select(.pmcid!="PMC12344082")|[("https://doi.org/"+.doi),.pmcid,.authorString,(.title|gsub("</?i>";"")),"full article",({"PMC12980224":12,"PMC13074312":0,"PMC13470819":15,"PMC6767300":60,"PMC7696640":99,"PMC8196874":75,"PMC8879539":50,"PMC9268579":60}[.pmcid]),"CC BY 4.0 main text","Table provenance and exceptions in scientific_review.md"]|@csv' data/raw/literature/epmc.json
for id in 8123927 31423073 33085291 32579390 35315688 9762773 20054773; do
 jq -r '[("https://doi.org/"+.resource_doi),("Figshare "+(.id|tostring)),([.authors[].full_name|gsub("\n";" ")]|join(", ")),(.title|gsub("\n";" ")),(if (.id==8123927 or .id==31423073 or .id==33085291) then "inspected supplement" else "abstract and terms" end),0,.license.name,("Supplement only. https://doi.org/"+.doi)]|@csv' data/raw/literature/$id.json
done
cat <<'CSV'
https://doi.org/10.1038/s41597-025-05559-8,Nature Scientific Data,Krasnov et al.,BigSolDB 2.0,source description,0,see dataset catalog,Older version overlap
https://zenodo.org/records/18660057,Zenodo,Malikov et al.,MixtureSolDB,release metadata,0,see dataset catalog,Do not duplicate endpoints
https://orbit.dtu.dk/en/publications/a-computer-aided-molecular-design-framework-for-crystallization-s/,DTU,see linked record,Computer-aided molecular design for crystallization solvent selection,abstract,0,no extraction,Solubility and operating constraints
https://doi.org/10.3390/molecules21050593,Molecules,see linked record,Cocrystal solubility in solvent and anti-solvent mixtures,abstract,0,no extraction,Separate crystal stoichiometry
https://www.sciencedirect.com/science/article/pii/S0378381210004565,Fluid Phase Equilibria,see linked record,Pharmaceutical pure and mixed solvent PC-SAFT,abstract,0,no extraction,Temperature extrapolation risk
https://www.sciencedirect.com/science/article/pii/S0098135425002741,Computers and Chemical Engineering,see linked record,Integrated mixture and process design with ML,abstract,0,no extraction,Constrained search
https://pure.ul.ie/en/publications/nucleation-kinetics-based-solvent-selection-for-the-liquid-antiso/,University of Limerick,see linked record,Nucleation kinetics in liquid antisolvent selection,abstract,0,no extraction,Requires kinetics data
https://www.sciencedirect.com/science/article/pii/S0022024823004888,Journal of Crystal Growth,see linked record,Antisolvent crystallization kinetics,abstract,0,no extraction,Metastable zone measurements
CSV
} > research/literature/literature_catalog.csv

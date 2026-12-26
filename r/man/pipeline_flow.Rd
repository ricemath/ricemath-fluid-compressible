% Made by r/tools/generate.py. Do not edit.
\name{pipeline_flow}
\alias{pipeline_flow}
\alias{pipeline_flow_f32}
\title{pipeline flow}
\description{Gives the gas flow of a pipeline from the pressures at its two ends, for one pipeline formula.}
\usage{
pipeline_flow(formula, input)
pipeline_flow_f32(formula, input)
}
\arguments{
\item{formula}{The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. (no unit)}
\item{input}{The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)}
}
\value{One number: the volume flow at the standard state in m^3/s.}

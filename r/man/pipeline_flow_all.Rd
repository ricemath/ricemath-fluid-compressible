% Made by r/tools/generate.py. Do not edit.
\name{pipeline_flow_all}
\alias{pipeline_flow_all}
\alias{pipeline_flow_all_f32}
\title{pipeline flow all}
\description{Gives the gas flow of a pipeline for all eight pipeline formulas.}
\usage{
pipeline_flow_all(input)
pipeline_flow_all_f32(input)
}
\arguments{
\item{input}{The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)}
}
\value{A list of 8 numbers: the flows in the order of the formula codes.}

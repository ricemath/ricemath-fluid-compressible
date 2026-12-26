% Made by r/tools/generate.py. Do not edit.
\name{pipeline_diameter}
\alias{pipeline_diameter}
\alias{pipeline_diameter_f32}
\title{pipeline diameter}
\description{Gives the pipe diameter that passes a given flow, for one pipeline formula.}
\usage{
pipeline_diameter(formula, input, q)
pipeline_diameter_f32(formula, input, q)
}
\arguments{
\item{formula}{The formula code: 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT. (no unit)}
\item{input}{The pipeline input: sg (gas specific gravity), t_avg (K), length (m), diameter (m), p1 and p2 (Pa), z_avg, efficiency, viscosity (Pa s), t_std (K) and p_std (Pa). Each is finite; the lengths, pressures and temperatures are above 0. (record)}
\item{q}{The volume flow at the standard state. (m^3/s)}
}
\value{One number: the diameter in metres.}

% Made by r/tools/generate.py. Do not edit.
\name{nozzle_pressure_ratios}
\alias{nozzle_pressure_ratios}
\alias{nozzle_pressure_ratios_f32}
\title{nozzle pressure ratios}
\description{Gives three characteristic pressure ratios of a converging-diverging nozzle of a given area ratio.}
\usage{
nozzle_pressure_ratios(area_ratio, k)
nozzle_pressure_ratios_f32(area_ratio, k)
}
\arguments{
\item{area_ratio}{The exit area over the throat area. (no unit)}
\item{k}{The ratio of specific heats. (no unit)}
}
\value{A list of 3 numbers: the pressure ratios r1, r2 and r3 (no unit), as the C header defines them.}

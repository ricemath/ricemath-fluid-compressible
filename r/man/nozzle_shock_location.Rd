% Made by r/tools/generate.py. Do not edit.
\name{nozzle_shock_location}
\alias{nozzle_shock_location}
\alias{nozzle_shock_location_f32}
\title{nozzle shock location}
\description{Finds the normal shock inside the diverging part of a nozzle for a given back pressure.}
\usage{
nozzle_shock_location(area_ratio, back_pressure_ratio, k)
nozzle_shock_location_f32(area_ratio, back_pressure_ratio, k)
}
\arguments{
\item{area_ratio}{The exit area over the throat area. (no unit)}
\item{back_pressure_ratio}{The back pressure over the stagnation pressure. (no unit)}
\item{k}{The ratio of specific heats. (no unit)}
}
\value{A list of 4 numbers: the Mach number before the shock, the area ratio at the shock, the exit Mach number and the total pressure ratio across the shock. It is an error when the back pressure puts no shock in the nozzle.}

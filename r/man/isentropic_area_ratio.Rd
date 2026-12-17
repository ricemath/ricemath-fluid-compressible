% Made by r/tools/generate.py. Do not edit.
\name{isentropic_area_ratio}
\alias{isentropic_area_ratio}
\alias{isentropic_area_ratio_f32}
\title{isentropic area ratio}
\description{Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.}
\usage{
isentropic_area_ratio(gamma, mach)
isentropic_area_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.}
}
\value{The ratio A/A*, the flow area over the throat area (no unit).}

% Made by r/tools/generate.py. Do not edit.
\name{isentropic_mach_from_area_ratio}
\alias{isentropic_mach_from_area_ratio}
\alias{isentropic_mach_from_area_ratio_f32}
\title{isentropic mach from area ratio}
\description{Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.}
\usage{
isentropic_mach_from_area_ratio(gamma, ratio, regime)
isentropic_mach_from_area_ratio_f32(gamma, ratio, regime)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): A/A*, the flow area over the throat area. It is finite and at least 1.}
\item{regime}{("subsonic" or "supersonic"): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.}
}
\value{The Mach number (no unit) on the branch that you chose.}
